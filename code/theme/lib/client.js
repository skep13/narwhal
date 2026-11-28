// Generated into lib/client.js by build.py — edit this template or build.py, not lib/client.js.
window.__ModuleLoader__.load({
	id: "dsh-narwhal-theme",
	factory: (require) => {
		var module = { exports: {} };
		var exports = module.exports;
		Object.defineProperty(exports, Symbol.toStringTag, { value: "Module" });
		const { jsx, jsxs } = require("react/jsx-runtime");

		const TOKENS = {
	"--dsw-static-neutral-bluish-00": {
		"light": "#ffffff",
		"dark": "#ffffff"
	},
	"--dsw-static-neutral-bluish-50": {
		"light": "#f3f4f6",
		"dark": "#f3f4f6"
	},
	"--dsw-static-neutral-bluish-55": {
		"light": "#f2f3f5",
		"dark": "#f2f3f5"
	},
	"--dsw-static-neutral-bluish-60": {
		"light": "#f0f2f4",
		"dark": "#f0f2f4"
	},
	"--dsw-static-neutral-bluish-75": {
		"light": "#eceef1",
		"dark": "#eceef1"
	},
	"--dsw-static-neutral-bluish-90": {
		"light": "#e9eaee",
		"dark": "#e9eaee"
	},
	"--dsw-static-neutral-bluish-100": {
		"light": "#e6e8ec",
		"dark": "#e6e8ec"
	},
	"--dsw-static-neutral-bluish-150": {
		"light": "#d8dae0",
		"dark": "#d8dae0"
	},
	"--dsw-static-neutral-bluish-200": {
		"light": "#c9cdd4",
		"dark": "#c9cdd4"
	},
	"--dsw-static-neutral-bluish-300": {
		"light": "#a3a9b4",
		"dark": "#a3a9b4"
	},
	"--dsw-static-neutral-bluish-310": {
		"light": "#a0a7b2",
		"dark": "#a0a7b2"
	},
	"--dsw-static-neutral-bluish-400": {
		"light": "#8a919c",
		"dark": "#8a919c"
	},
	"--dsw-static-neutral-bluish-500": {
		"light": "#7c848f",
		"dark": "#7c848f"
	},
	"--dsw-static-neutral-bluish-600": {
		"light": "#6f7682",
		"dark": "#6f7682"
	},
	"--dsw-static-neutral-bluish-700": {
		"light": "#4a505a",
		"dark": "#4a505a"
	},
	"--dsw-static-neutral-bluish-750": {
		"light": "#3a3f47",
		"dark": "#3a3f47"
	},
	"--dsw-static-neutral-bluish-800": {
		"light": "#2e323a",
		"dark": "#2e323a"
	},
	"--dsw-static-neutral-bluish-850": {
		"light": "#272a31",
		"dark": "#272a31"
	},
	"--dsw-static-neutral-bluish-875": {
		"light": "#22252b",
		"dark": "#22252b"
	},
	"--dsw-static-neutral-bluish-900": {
		"light": "#1e2025",
		"dark": "#1e2025"
	},
	"--dsw-static-neutral-bluish-950": {
		"light": "#17181c",
		"dark": "#17181c"
	},
	"--dsw-static-neutral-bluish-1000": {
		"light": "#111215",
		"dark": "#111215"
	},
	"--dsw-static-neutral-00": {
		"light": "#ffffff",
		"dark": "#ffffff"
	},
	"--dsw-static-neutral-50": {
		"light": "#f3f4f6",
		"dark": "#f3f4f6"
	},
	"--dsw-static-neutral-100": {
		"light": "#e6e8ec",
		"dark": "#e6e8ec"
	},
	"--dsw-static-neutral-150": {
		"light": "#d8dae0",
		"dark": "#d8dae0"
	},
	"--dsw-static-neutral-200": {
		"light": "#c9cdd4",
		"dark": "#c9cdd4"
	},
	"--dsw-static-neutral-250": {
		"light": "#b6bbc4",
		"dark": "#b6bbc4"
	},
	"--dsw-static-neutral-300": {
		"light": "#a3a9b4",
		"dark": "#a3a9b4"
	},
	"--dsw-static-neutral-400": {
		"light": "#8a919c",
		"dark": "#8a919c"
	},
	"--dsw-static-neutral-500": {
		"light": "#7c848f",
		"dark": "#7c848f"
	},
	"--dsw-static-neutral-550": {
		"light": "#767d88",
		"dark": "#767d88"
	},
	"--dsw-static-neutral-600": {
		"light": "#6f7682",
		"dark": "#6f7682"
	},
	"--dsw-static-neutral-700": {
		"light": "#4a505a",
		"dark": "#4a505a"
	},
	"--dsw-static-neutral-800": {
		"light": "#2e323a",
		"dark": "#2e323a"
	},
	"--dsw-static-neutral-850": {
		"light": "#272a31",
		"dark": "#272a31"
	},
	"--dsw-static-neutral-900": {
		"light": "#1e2025",
		"dark": "#1e2025"
	},
	"--dsw-static-neutral-1000": {
		"light": "#111215",
		"dark": "#111215"
	},
	"--dsw-static-deepseek-50": {
		"light": "#e8fbfb",
		"dark": "#e8fbfb"
	},
	"--dsw-static-deepseek-100": {
		"light": "#c9f4f4",
		"dark": "#c9f4f4"
	},
	"--dsw-static-deepseek-200": {
		"light": "#9ee9e9",
		"dark": "#9ee9e9"
	},
	"--dsw-static-deepseek-300": {
		"light": "#6fdddd",
		"dark": "#6fdddd"
	},
	"--dsw-static-deepseek-400": {
		"light": "#52d7d7",
		"dark": "#52d7d7"
	},
	"--dsw-static-deepseek-450": {
		"light": "#47d4d5",
		"dark": "#47d4d5"
	},
	"--dsw-static-deepseek-500": {
		"light": "#3ed2d3",
		"dark": "#3ed2d3"
	},
	"--dsw-static-deepseek-600": {
		"light": "#22a9ab",
		"dark": "#22a9ab"
	},
	"--dsw-static-deepseek-800": {
		"light": "#145e60",
		"dark": "#145e60"
	},
	"--dsw-static-deepseek-900": {
		"light": "#173638",
		"dark": "#173638"
	},
	"--dsw-static-blue-50": {
		"light": "#f3f0ff",
		"dark": "#f3f0ff"
	},
	"--dsw-static-blue-75": {
		"light": "#ebe6ff",
		"dark": "#ebe6ff"
	},
	"--dsw-static-blue-100": {
		"light": "#e2dbff",
		"dark": "#e2dbff"
	},
	"--dsw-static-blue-300": {
		"light": "#c4b8ff",
		"dark": "#c4b8ff"
	},
	"--dsw-static-blue-400": {
		"light": "#b2a4ff",
		"dark": "#b2a4ff"
	},
	"--dsw-static-blue-450": {
		"light": "#a99aff",
		"dark": "#a99aff"
	},
	"--dsw-static-blue-500": {
		"light": "#a594ff",
		"dark": "#a594ff"
	},
	"--dsw-static-blue-600": {
		"light": "#8574e0",
		"dark": "#8574e0"
	},
	"--dsw-static-blue-800": {
		"light": "#3f3770",
		"dark": "#3f3770"
	},
	"--dsw-static-blue-900": {
		"light": "#2a2645",
		"dark": "#2a2645"
	},
	"--dsw-static-blue-950": {
		"light": "#1e1b33",
		"dark": "#1e1b33"
	},
	"--dsw-alias-bg-base": {
		"light": "#17181c",
		"dark": "#17181c"
	},
	"--dsw-alias-bg-layer-1": {
		"light": "#1e2025",
		"dark": "#1e2025"
	},
	"--dsw-alias-bg-layer-2": {
		"light": "#262a31",
		"dark": "#262a31"
	},
	"--dsw-alias-bg-layer-3": {
		"light": "#2e323a",
		"dark": "#2e323a"
	},
	"--dsw-alias-brand-primary": {
		"light": "#3ed2d3",
		"dark": "#3ed2d3"
	},
	"--dsw-alias-brand-primary-invert": {
		"light": "#0c1415",
		"dark": "#0c1415"
	},
	"--dsw-alias-button-primary-fill": {
		"light": "#3ed2d3",
		"dark": "#3ed2d3"
	},
	"--dsw-alias-button-primary-hover": {
		"light": "#6fdddd",
		"dark": "#6fdddd"
	},
	"--dsw-alias-label-primary-foreground": {
		"light": "#0c1415",
		"dark": "#0c1415"
	},
	"--dsw-alias-brand-primary-new-colorprimary-new-color": {
		"light": "#3ed2d3",
		"dark": "#3ed2d3"
	},
	"--dsw-alias-link": {
		"light": "#3ed2d3",
		"dark": "#3ed2d3"
	},
	"--dsw-alias-interactive-bg-hover": {
		"light": "#ffffff0d",
		"dark": "#ffffff0d"
	},
	"--dsw-alias-interactive-bg-active": {
		"light": "#ffffff17",
		"dark": "#ffffff17"
	},
	"--dsw-alias-interactive-bg-hover-accent": {
		"light": "#3ed2d326",
		"dark": "#3ed2d326"
	},
	"--dsw-alias-bg-document-selection": {
		"light": "#3ed2d34d",
		"dark": "#3ed2d34d"
	},
	"--dsw-alias-label-deep-diving": {
		"light": "#a594ff",
		"dark": "#a594ff"
	},
	"--dsw-alias-label-deep-diving-shimmer": {
		"light": "#d9d1ff",
		"dark": "#d9d1ff"
	},
	"--dsw-alias-markdown-inline-code": {
		"light": "#1f2227",
		"dark": "#1f2227"
	},
	"--dsw-alias-markdown-code-block": {
		"light": "#1f2227",
		"dark": "#1f2227"
	},
	"--dsw-alias-markdown-code-block-banner": {
		"light": "#262a30",
		"dark": "#262a30"
	},
	"--dsw-alias-border-l1": {
		"light": "#2c3038",
		"dark": "#2c3038"
	},
	"--dsw-alias-border-l2": {
		"light": "#2c3038",
		"dark": "#2c3038"
	},
	"--dsw-alias-border-l3": {
		"light": "#353a43",
		"dark": "#353a43"
	},
	"--dsw-alias-border-l4": {
		"light": "#3f444e",
		"dark": "#3f444e"
	},
	"--dsw-alias-scrollbar-bg-l1": {
		"light": "#2e323a",
		"dark": "#2e323a"
	},
	"--dsw-alias-scrollbar-bg-l2": {
		"light": "#2e323a",
		"dark": "#2e323a"
	},
	"--dsw-alias-scrollbar-hover-l1": {
		"light": "#4a505a",
		"dark": "#4a505a"
	},
	"--dsw-alias-scrollbar-hover-l2": {
		"light": "#4a505a",
		"dark": "#4a505a"
	},
	"--dsw-alias-bg-mask-drop": {
		"light": "#111215b3",
		"dark": "#111215b3"
	},
	"--dsw-font-family": {
		"light": "-apple-system, BlinkMacSystemFont, \"SF Pro Text\", \"Inter\", sans-serif",
		"dark": "-apple-system, BlinkMacSystemFont, \"SF Pro Text\", \"Inter\", sans-serif"
	},
	"--ds-font-family-code": {
		"light": "ui-monospace, \"SF Mono\", Menlo, monospace",
		"dark": "ui-monospace, \"SF Mono\", Menlo, monospace"
	}
};
		const CSS = "\n/* ============ Narwhal \u00b7 Code: the chat's look, for the coding agent ============ */\n:root {\n  --n-bg: #17181c; --n-side: #1e2025; --n-hover: #272a31; --n-active: #2e323a;\n  --n-text: #e6e8ec; --n-dim: #a3a9b4; --n-faint: #6f7682; --n-line: #2c3038;\n  --n-bubble: #262a31; --n-code: #1f2227;\n  --n-accent: #3ed2d3; --n-accent-soft: #173638; --n-ink: #0c1415;\n  --n-violet: #a594ff; --n-violet-soft: #2a2645;\n  --n-mono: ui-monospace, \"SF Mono\", Menlo, monospace;\n}\nhtml, body { background: var(--n-bg); color-scheme: dark; }\n::selection { background: rgba(62,210,211,.3); }\n\n/* sidebar */\n[class*=\"_sidebarCol\"] { background: var(--n-side) !important; box-shadow: inset -1px 0 0 var(--n-line); }\n[class*=\"_sectionLabel\"] { font-size: 12px !important; font-weight: 500 !important; color: var(--n-faint) !important; letter-spacing: 0; text-transform: none; }\nbutton[class*=\"_newSession\"] {\n  background: var(--n-accent-soft) !important; color: var(--n-accent) !important; border: 0 !important;\n  border-radius: 12px !important; font-weight: 600 !important; box-shadow: none !important;\n}\nbutton[class*=\"_newSession\"]:hover { filter: brightness(1.12); }\n[class*=\"_sessionRow\"] { border-radius: 10px !important; }\n[class*=\"_sessionRow\"][class*=\"_selected\"] { background: var(--n-active) !important; box-shadow: none; }\n[class*=\"_projectRow\"] [class*=\"_title\"] { font-weight: 600; }\n\n/* brand: logo, name, Code tag, and the way back to the chat */\n.n-brand { display: inline-flex; align-items: center; gap: 8px; }\n.n-word { font-weight: 650; font-size: 18px; letter-spacing: -.01em; color: var(--n-text); }\n.n-tag { font: 600 10.5px/1 var(--n-mono); letter-spacing: .06em; text-transform: uppercase; color: var(--n-violet);\n  background: var(--n-violet-soft); padding: 4px 6px; border-radius: 6px; }\n#narwhal-chat {\n  position: fixed; top: 10px; right: 14px; z-index: 2147483000; display: inline-flex; align-items: center; gap: 6px;\n  height: 30px; padding: 0 12px 0 9px; border-radius: 999px; border: 1px solid var(--n-line);\n  background: var(--n-side); color: var(--n-dim); font: 500 13px/1 -apple-system, sans-serif; cursor: pointer;\n}\n#narwhal-chat:hover { color: var(--n-text); background: var(--n-hover); }\n#narwhal-chat svg { color: var(--n-accent); }\n\n/* start screen */\n[class*=\"_titleGroup\"] > span:first-child {\n  font-size: 30px !important; font-weight: 600 !important; letter-spacing: -.015em; color: var(--n-text) !important;\n}\n[class*=\"_previewBadge\"] { display: none !important; }\n\n/* composer */\n[class*=\"_root\"] > [class*=\"_card\"] {\n  background: var(--n-bg) !important; border: 1px solid var(--n-line) !important; border-radius: 24px !important;\n  box-shadow: 0 1px 2px rgba(0,0,0,.3), 0 8px 28px rgba(0,0,0,.35) !important;\n}\n[class*=\"_root\"] > [class*=\"_card\"]:focus-within { border-color: color-mix(in srgb, var(--n-accent) 45%, var(--n-line)) !important; }\nbutton[aria-label=\"Send message\"] { background: var(--n-accent) !important; color: var(--n-ink) !important; box-shadow: none !important; }\nbutton[aria-label=\"Send message\"]:disabled { background: var(--n-active) !important; color: var(--n-faint) !important; }\nbutton[aria-label=\"Stop generating\"] { background: var(--n-text) !important; color: var(--n-bg) !important; box-shadow: none !important; }\n\n/* readouts (tok/s, tokens, context) */\n[class*=\"_pill\"] { font-family: var(--n-mono) !important; color: var(--n-dim) !important; }\n\n/* conversation */\n[class*=\"_userStack\"] [class*=\"_bubble\"] { background: var(--n-bubble) !important; border: 0; border-radius: 18px !important; box-shadow: none; }\n[class*=\"_markdown\"] h1, [class*=\"_markdown\"] h2, [class*=\"_markdown\"] h3 { color: var(--n-text); font-weight: 650; }\n[class*=\"_markdown\"] a { color: var(--n-accent) !important; text-decoration-color: rgba(62,210,211,.4); }\n[class*=\"_markdown\"] li::marker { color: var(--n-faint); }\n[class*=\"_markdown\"] blockquote { border-left: 3px solid var(--n-line) !important; color: var(--n-dim); }\npre { background: var(--n-code) !important; border: 1px solid var(--n-line) !important; border-radius: 12px; }\ncode { font-family: var(--n-mono) !important; }\n[class*=\"_markdown\"] :not(pre) > code { background: var(--n-code) !important; border: 1px solid var(--n-line); border-radius: 6px; }\n[class*=\"_fileLink\"] { border-color: var(--n-line) !important; }\n\n* { scrollbar-color: #2e323a transparent; }\n*::-webkit-scrollbar-thumb { background: #2e323a; border-radius: 6px; }\n*::-webkit-scrollbar-thumb:hover { background: #4a505a; }\n";
		// The narwhal logo, read from the chat page (app/ui/index.html) by build.py.
		const MARK = {"viewBox": "322 -282 2460 2460", "svg": "<g transform=\"translate(0.000000,2048.000000) scale(0.100000,-0.100000)\" fill=\"currentColor\"><path d=\"M27115 16650 c-38 -15 -164 -65 -280 -110 -246 -96 -220 -85 -365 -145 -63 -25 -140 -56 -170 -67 -56 -20 -79 -29 -162 -67 -26 -11 -51 -21 -55 -21 -5 0 -55 -18 -113 -41 -128 -50 -136 -53 -180 -72 -19 -8 -111 -45 -205 -82 -199 -78 -200 -78 -245 -98 -19 -9 -60 -25 -90 -37 -30 -12 -78 -32 -108 -46 -29 -13 -57 -24 -62 -24 -5 0 -33 -11 -62 -24 -29 -13 -89 -39 -133 -56 -44 -17 -93 -37 -110 -45 -16 -7 -66 -27 -110 -45 -308 -124 -369 -150 -457 -189 -26 -11 -50 -21 -53 -21 -2 0 -34 -13 -70 -30 -36 -16 -68 -30 -70 -30 -3 0 -24 -9 -48 -19 -23 -10 -62 -26 -87 -36 -25 -9 -58 -22 -75 -30 -16 -7 -46 -19 -65 -28 -19 -8 -57 -25 -85 -37 -27 -12 -65 -28 -82 -36 -18 -8 -48 -20 -65 -28 -18 -8 -57 -24 -87 -36 -30 -11 -73 -29 -95 -40 -23 -10 -77 -32 -121 -50 -82 -33 -106 -43 -187 -79 -26 -11 -50 -21 -53 -21 -2 0 -34 -13 -70 -30 -36 -16 -67 -30 -70 -30 -4 0 -190 -79 -260 -110 -22 -10 -89 -39 -150 -64 -60 -26 -119 -50 -130 -55 -11 -5 -36 -16 -55 -24 -19 -8 -56 -24 -81 -35 -25 -12 -70 -31 -100 -42 -29 -12 -77 -32 -107 -46 -29 -13 -55 -24 -57 -24 -2 0 -28 -11 -57 -24 -125 -56 -147 -66 -223 -96 -76 -30 -98 -40 -223 -96 -29 -13 -55 -24 -57 -24 -2 0 -30 -12 -62 -26 -32 -14 -73 -32 -90 -40 -18 -8 -48 -20 -65 -28 -18 -8 -78 -33 -133 -56 -55 -24 -120 -51 -145 -62 -25 -11 -60 -26 -77 -34 -18 -8 -48 -20 -65 -28 -18 -8 -53 -23 -78 -34 -25 -11 -90 -39 -145 -62 -93 -39 -122 -52 -231 -101 -22 -10 -65 -27 -94 -39 -29 -12 -74 -30 -99 -42 -109 -48 -131 -58 -215 -92 -50 -20 -98 -36 -108 -36 -11 0 -52 22 -92 50 -78 52 -129 83 -186 111 -56 28 -170 79 -175 79 -3 0 -24 9 -48 19 -95 43 -261 95 -419 130 -115 26 -137 30 -208 40 -190 27 -260 31 -504 31 -266 0 -363 -8 -606 -50 -199 -34 -488 -112 -675 -182 -44 -17 -105 -39 -135 -50 -30 -11 -74 -29 -97 -39 -24 -11 -45 -19 -47 -19 -13 0 -329 -153 -426 -206 -36 -19 -99 -54 -140 -76 -99 -54 -123 -68 -200 -116 -156 -95 -335 -211 -402 -259 -172 -124 -317 -226 -373 -265 -33 -23 -80 -58 -105 -78 -25 -20 -79 -60 -120 -88 -41 -29 -115 -81 -165 -116 -116 -83 -575 -389 -663 -442 -113 -69 -292 -174 -297 -174 -2 0 -28 -14 -57 -31 -88 -52 -566 -289 -583 -289 -2 0 -33 -13 -67 -28 -35 -16 -112 -48 -173 -71 -60 -24 -119 -47 -130 -51 -147 -60 -440 -151 -635 -199 -262 -63 -331 -77 -502 -106 -207 -34 -563 -65 -755 -65 -217 0 -510 30 -688 70 -432 98 -684 201 -981 400 -148 100 -335 271 -432 396 -40 52 -124 215 -141 274 -7 25 -17 58 -22 74 -12 38 -12 214 0 252 5 16 15 49 22 74 23 77 74 172 137 255 61 81 110 130 302 305 238 215 357 343 459 493 64 93 131 255 157 377 17 77 18 276 3 334 -6 22 -15 59 -21 81 -23 87 -81 203 -116 232 -37 31 -69 29 -128 -8 -223 -142 -391 -222 -669 -319 -341 -119 -401 -143 -544 -214 -347 -172 -525 -386 -582 -701 -7 -38 -15 -73 -18 -77 -4 -4 -33 11 -66 33 -115 77 -347 185 -460 214 -48 12 -79 18 -240 47 -91 16 -491 16 -610 0 -289 -40 -351 -50 -685 -112 -347 -64 -540 -92 -865 -126 -110 -11 -229 -14 -446 -12 -280 3 -298 2 -318 -16 -31 -29 -28 -82 10 -141 150 -237 469 -494 779 -629 134 -58 181 -77 275 -108 67 -22 85 -28 200 -57 118 -31 209 -49 420 -81 146 -23 299 -30 725 -35 614 -7 693 -11 900 -54 160 -33 303 -111 410 -222 90 -93 136 -197 179 -394 26 -120 31 -140 72 -275 34 -116 125 -394 138 -425 33 -75 42 -97 65 -153 45 -113 60 -145 145 -317 46 -93 102 -199 123 -234 21 -34 38 -64 38 -66 0 -13 208 -334 279 -430 227 -307 306 -400 526 -621 436 -438 898 -772 1433 -1037 177 -87 212 -103 307 -143 22 -9 58 -24 81 -35 222 -100 635 -225 993 -300 35 -8 65 -19 68 -26 4 -11 -52 -131 -106 -225 -11 -21 -30 -54 -41 -74 -57 -100 -255 -381 -326 -464 -168 -193 -282 -315 -493 -523 -255 -252 -323 -325 -393 -419 -92 -122 -128 -210 -128 -313 0 -61 4 -77 29 -118 35 -54 86 -90 156 -112 57 -17 239 -20 326 -6 30 5 90 15 134 22 392 60 875 236 1254 456 53 31 111 64 129 74 50 29 269 177 347 235 299 221 576 492 842 821 133 164 184 234 316 434 177 269 226 350 324 529 17 30 52 93 78 140 44 80 247 487 330 664 187 398 314 652 405 806 16 28 30 53 30 56 0 3 14 25 30 49 17 24 30 46 30 49 0 11 157 244 231 343 43 57 79 109 79 114 0 20 -309 -41 -535 -107 -127 -36 -362 -118 -470 -163 -278 -117 -591 -272 -785 -389 -116 -70 -418 -272 -496 -332 -258 -199 -373 -299 -566 -488 l-146 -144 -79 -9 c-113 -12 -540 -11 -663 1 -200 20 -295 31 -345 41 -128 25 -166 33 -250 51 -263 59 -477 122 -642 189 -13 5 -33 13 -45 18 -80 30 -144 59 -288 129 -74 36 -151 76 -170 88 -19 12 -84 51 -145 86 -363 213 -713 531 -995 903 -61 81 -92 127 -207 315 -53 86 -162 314 -202 423 -11 31 -30 81 -41 110 -45 121 -62 189 -51 200 7 7 49 -15 148 -80 76 -50 154 -99 173 -110 115 -67 231 -127 313 -162 26 -12 66 -30 90 -40 287 -130 726 -241 1102 -281 55 -5 141 -15 190 -20 117 -13 614 -13 747 0 57 5 153 14 213 20 154 15 272 33 465 70 175 35 277 59 465 112 88 24 102 28 165 48 36 11 81 25 100 31 19 6 60 20 90 31 30 11 80 29 110 40 30 11 64 24 75 28 11 4 40 16 65 25 25 9 60 23 78 31 17 8 47 20 65 28 31 13 72 31 175 77 108 48 307 152 457 239 88 51 175 101 192 111 33 19 277 183 388 261 147 103 464 360 929 752 27 22 58 48 70 56 12 8 60 46 107 85 436 357 921 658 1369 852 19 9 49 21 65 28 31 14 76 30 247 91 292 103 674 173 948 174 283 0 618 -72 850 -183 302 -145 549 -352 717 -603 38 -56 51 -77 101 -166 23 -41 90 -198 103 -241 54 -175 54 -178 -26 -216 -36 -17 -68 -31 -71 -31 -25 0 -612 -296 -676 -341 -14 -11 -28 -19 -31 -19 -20 0 -438 -275 -589 -387 -91 -68 -295 -228 -308 -243 -3 -3 -34 -30 -70 -60 -36 -30 -90 -77 -120 -105 -30 -29 -79 -74 -109 -101 -160 -145 -518 -546 -712 -794 -117 -151 -401 -530 -438 -585 -128 -189 -621 -833 -728 -950 -10 -11 -33 -38 -52 -60 -186 -219 -604 -640 -771 -775 -30 -25 -66 -55 -80 -68 -14 -13 -100 -84 -192 -158 -93 -74 -168 -139 -168 -144 0 -17 131 -6 330 29 30 6 80 15 110 20 104 19 255 51 335 71 102 27 221 59 263 71 17 5 47 13 65 17 61 16 482 161 556 191 41 17 78 31 82 31 9 0 24 7 141 59 26 11 50 21 53 21 11 0 209 92 410 191 178 88 277 141 410 219 50 29 110 64 135 77 99 55 430 271 585 382 117 84 401 302 464 356 227 195 308 270 491 454 240 241 366 383 557 631 78 101 290 422 363 550 208 363 358 739 435 1095 34 155 47 453 25 567 -34 177 -30 160 -64 268 -23 73 -67 180 -108 259 -21 41 -38 80 -38 87 0 7 12 19 28 27 15 7 81 42 147 77 66 34 185 96 265 138 80 41 179 93 220 115 41 22 152 79 245 127 94 48 206 106 250 130 151 80 240 127 460 240 121 62 258 133 305 158 47 25 153 80 235 122 283 146 460 237 575 297 63 33 201 104 305 158 105 54 253 130 330 170 77 40 221 114 320 165 99 51 243 125 320 165 77 40 219 113 315 163 96 49 234 120 305 157 125 65 280 145 580 300 77 39 221 114 320 165 316 163 522 268 845 432 721 367 670 339 670 372 0 54 -58 59 -165 16z\"/> <path d=\"M17825 12586 c-117 -29 -205 -99 -250 -198 -109 -239 60 -507 320 -508 138 0 269 79 324 195 67 145 38 307 -76 416 -58 56 -99 78 -178 95 -72 16 -76 16 -140 0z\"/> <path d=\"M18690 8790 c-132 -102 -564 -402 -688 -479 -45 -28 -119 -74 -164 -102 -124 -78 -257 -155 -388 -226 -41 -23 -104 -57 -140 -77 -36 -20 -129 -68 -207 -107 -79 -40 -143 -78 -143 -85 0 -17 123 -108 287 -211 126 -80 475 -263 583 -306 45 -18 117 -48 175 -73 17 -7 62 -24 100 -39 39 -15 80 -31 93 -36 12 -5 32 -13 45 -18 12 -5 99 -39 192 -76 94 -37 186 -74 205 -82 79 -35 97 -42 150 -63 168 -66 201 -74 315 -74 98 -1 116 2 165 25 92 43 166 139 202 259 18 62 15 323 -5 415 -39 178 -97 367 -138 447 -5 10 -9 23 -9 29 0 25 -183 384 -268 526 -114 190 -268 403 -291 403 -3 0 -35 -23 -71 -50z\"/></g>"};

		// Greeting by time of day; picked once per page load.
		const NAME = "Jacob";
		const GREETINGS = {
			night:     ["Hello, night owl", "Up late, " + NAME + "?", "Back at it, " + NAME],
			morning:   ["Good morning, " + NAME, "Back at it, " + NAME, "What are we building, " + NAME + "?"],
			afternoon: ["Good afternoon, " + NAME, "Back at it, " + NAME, "What are we building, " + NAME + "?"],
			evening:   ["Good evening, " + NAME, "Back at it, " + NAME, "What are we building, " + NAME + "?"]
		};
		const hour = new Date().getHours();
		const slot = hour < 5 ? "night" : hour < 12 ? "morning" : hour < 18 ? "afternoon" : hour < 23 ? "evening" : "night";
		const HEADLINE = GREETINGS[slot][Math.floor(Math.random() * GREETINGS[slot].length)];

		function NarwhalMark({ size }) {
			const s = typeof size === "number" ? size : 24;
			return jsx("svg", {
				width: s, height: s, viewBox: MARK.viewBox, "aria-hidden": true,
				style: { color: "var(--n-accent)", flex: "none" },
				dangerouslySetInnerHTML: { __html: MARK.svg }
			});
		}

		function NarwhalName() {
			return jsxs("span", { className: "n-brand", children: [
				jsx("span", { className: "n-word", children: "narwhal" }),
				jsx("span", { className: "n-tag", children: "code" })
			] });
		}

		// Inside Narwhal.app the page can ask the window to show the chat again.
		const inApp = !!(window.ipc && window.ipc.postMessage);
		function toChat() { if (inApp) window.ipc.postMessage("chat"); }

		const inject = ["theme", "slots"];
		function apply(ctx) {
			ctx.effect(() => ctx.theme.overrideTokens("dsh-narwhal-theme", TOKENS));
			try { ctx.theme.setTheme("dark"); } catch (e) {}
			const forceDark = () => { if (!document.body.hasAttribute("data-ds-dark-theme")) document.body.setAttribute("data-ds-dark-theme", ""); };
			forceDark();
			const bodyObs = new MutationObserver(forceDark);
			bodyObs.observe(document.body, { attributes: true, attributeFilter: ["data-ds-dark-theme"] });

			const style = document.createElement("style");
			style.id = "dsh-narwhal-theme";
			style.textContent = CSS;
			document.head.appendChild(style);

			let back = null;
			if (inApp) {
				back = document.createElement("button");
				back.id = "narwhal-chat";
				back.title = "Back to the chat (⌘1)";
				back.innerHTML = '<svg width="14" height="14" viewBox="0 0 24 24"><path d="M5 6.5A2.5 2.5 0 0 1 7.5 4h9A2.5 2.5 0 0 1 19 6.5v7a2.5 2.5 0 0 1-2.5 2.5H11l-4.5 4v-4A2.5 2.5 0 0 1 5 13.5z" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/></svg>Chat';
				back.addEventListener("click", (e) => { e.preventDefault(); e.stopPropagation(); toChat(); });
				document.body.appendChild(back);
			}

			// Tab title + start-screen headline.
			const fix = () => {
				if (document.title.includes("DeepSeek Harness")) document.title = document.title.replace("DeepSeek Harness", "Narwhal · Code");
				for (const el of document.querySelectorAll('[class*="_titleGroup"] > span:first-child')) {
					if (el.textContent !== HEADLINE) el.textContent = HEADLINE;
				}
			};
			fix();
			const domObs = new MutationObserver(fix);
			domObs.observe(document.documentElement, { childList: true, subtree: true, characterData: true });
			ctx.effect(() => () => { bodyObs.disconnect(); domObs.disconnect(); style.remove(); if (back) back.remove(); });

			ctx.slots.inject("sidebar.brand.mark", () => ctx.slots.inject("sidebar.brand.name", function* () {
				yield ctx.slots.register({ name: "sidebar.brand.mark" }, NarwhalMark);
				yield ctx.slots.register({ name: "sidebar.brand.name" }, NarwhalName);
			}));
			ctx.slots.inject("conversation.hero.brand.mark", function* () {
				yield ctx.slots.register({ name: "conversation.hero.brand.mark" }, () => NarwhalMark({ size: 56 }));
			});
		}
		exports.apply = apply;
		exports.inject = inject;
		return module.exports;
	}
});
