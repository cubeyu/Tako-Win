
// 180×180 pt transparent goo window. The canvas backing store is scaled by devicePixelRatio
// (capped at 3) so the blob does not go soft; geometry is written in CSS points, never in
// backing-store pixels.
var W = 180, H = 180;
var canvas = document.getElementById("goo");
var ctx = canvas.getContext("2d");

function syncBacking() {
  var dpr = Math.min(window.devicePixelRatio || 1, 3);
  var bw = Math.round(W * dpr), bh = Math.round(H * dpr);
  if (canvas.width !== bw || canvas.height !== bh) {
    canvas.width = bw;
    canvas.height = bh;
  }
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  return dpr;
}
var dpr = syncBacking();

// BRIEF §2: ink #111112, paper white #fbfbfa; the wet highlight is white at alpha 0.62.
// Contact shadow is the only shadow in the scene: black alpha 0.14, R*0.85 × 5.
//
// Every colour the blob draws with lives in PALETTE; nothing else in the scene has a literal.
// This is dress-up axis #1 (ROADMAP 0.5.x): `window.tako.palette({ ink: "#..." })` swaps any
// subset at runtime and the very next frame uses it, because the draw code reads the mirrors
// below once per frame instead of capturing them at load.
var PALETTE_KEYS = ["ink", "gloss", "shadow", "eyeWhite", "recDot", "cover"];
var PALETTE = {
  ink: "#111112",                      // body, legs, arms, pupils, brow, Z glyphs
  gloss: "rgba(255, 255, 255, 0.62)",  // the wet highlight
  shadow: "rgba(0, 0, 0, 0.14)",       // contact shadow, the only one in the scene
  eyeWhite: "#fbfbfa",                 // sclera
  recDot: "#b53a2c",                   // recording indicator (bridge-driven)
  cover: "#ffffff"                     // face detail drawn on top of the body: pupil sparkle,
                                       // mouth, lit lid — must contrast with ink, so a light
                                       // skin flips this one to a dark value
};
// Draw-code mirrors of PALETTE; applyPalette() is the only thing that writes them.
var INK = PALETTE.ink;
var GLOSS = PALETTE.gloss;
var SHADOW = PALETTE.shadow;
var EYE_WHITE = PALETTE.eyeWhite;
var REC_DOT = PALETTE.recDot;
var COVER = PALETTE.cover;

function paletteCopy() {
  var out = {};
  for (var i = 0; i < PALETTE_KEYS.length; i++) out[PALETTE_KEYS[i]] = PALETTE[PALETTE_KEYS[i]];
  return out;
}

// "#rrggbb" + alpha → "rgba(r,g,b,a)", the exact string form the face used literals for before.
// Anything else (a colour that already carries its own alpha, a named colour) is returned as-is:
// we cannot splice an alpha into it, and guessing would be worse than shipping its own value.
function withAlpha(color, a) {
  if (typeof color !== "string" || color.length !== 7 || color.charAt(0) !== "#") return color;
  var n = parseInt(color.slice(1), 16);
  if (isNaN(n)) return color;
  return "rgba(" + ((n >> 16) & 255) + "," + ((n >> 8) & 255) + "," + (n & 255) + "," + a + ")";
}

// Merge a subset, then re-point the mirrors. Unknown keys and non-string / blank values are
// ignored: one typo from a future skin must never paint the blob with "undefined" or blank it.
function applyPalette(patch) {
  if (patch && typeof patch === "object") {
    for (var i = 0; i < PALETTE_KEYS.length; i++) {
      var k = PALETTE_KEYS[i], v = patch[k];
      if (typeof v === "string" && v.trim() !== "") PALETTE[k] = v;
    }
  }
  INK = PALETTE.ink;
  GLOSS = PALETTE.gloss;
  SHADOW = PALETTE.shadow;
  EYE_WHITE = PALETTE.eyeWhite;
  REC_DOT = PALETTE.recDot;
  COVER = PALETTE.cover;
  return paletteCopy();
}

// Dress-up axis #2: what it wears. Same contract as PALETTE — a table of slots whose default is
// "none", so a blob nobody has dressed draws exactly the pixels it drew before this axis existed.
// Values are named, not free text: only what AXES lists can be worn, everything else is ignored.
var AXES = {
  accessory: ["none", "bowTie"]   // none: nothing worn; bowTie: a bow on top of the head
};
var DRESS = { accessory: "none" };

// A copy, not the live object: a caller must not be able to undress the blob by holding on to it.
function dressCopy() {
  var out = {};
  for (var key in AXES) if (AXES.hasOwnProperty(key)) out[key] = DRESS[key];
  return out;
}

// Merge a subset, one listed value at a time. An axis nobody declared and a value nobody wears are
// both dropped instead of guessed — a skin with a typo keeps the accessory it already had.
function applyDress(patch) {
  if (patch && typeof patch === "object") {
    for (var key in AXES) {
      if (!AXES.hasOwnProperty(key)) continue;
      var v = patch[key];
      if (typeof v !== "string") continue;
      for (var i = 0; i < AXES[key].length; i++) {
        if (AXES[key][i] === v) DRESS[key] = v;
      }
    }
  }
  return dressCopy();
}

var C = { x: 90, y: 88 };
var R = 44;
