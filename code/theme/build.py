#!/usr/bin/env python3
"""Generate lib/client.js (the DSH browser bundle) for Narwhal's coding agent.
Run after editing the palette or CSS here:  python3 build.py

The colours are the chat's dark palette (app/ui/index.html), and the logo is
read from that page too, so there is one copy of each. Dark only: DSH's light
mode gets the same values."""
import json, pathlib, re
HERE = pathlib.Path(__file__).parent
UI = HERE.parent.parent / 'app' / 'ui' / 'index.html'

def hx(c): c = c.lstrip('#'); return [int(c[i:i+2], 16) for i in (0, 2, 4)]
def mix(a, b, t): return '#' + ''.join(f'{round(x+(y-x)*t):02x}' for x, y in zip(hx(a), hx(b)))

# The narwhal mark, straight from the chat page.
page = UI.read_text()
sym = re.search(r'<symbol id="mark" viewBox="([^"]+)">(.*?)</symbol>', page, re.S)
if not sym:
    raise SystemExit(f'no <symbol id="mark"> in {UI}')
MARK = {'viewBox': sym.group(1), 'svg': sym.group(2)}

# DSH lightness index (0 = lightest .. 1000 = darkest) -> Narwhal's greys.
ANCHORS = [(0, '#ffffff'), (50, '#f3f4f6'), (100, '#e6e8ec'), (200, '#c9cdd4'), (300, '#a3a9b4'),
           (400, '#8a919c'), (600, '#6f7682'), (700, '#4a505a'), (750, '#3a3f47'), (800, '#2e323a'),
           (850, '#272a31'), (875, '#22252b'), (900, '#1e2025'), (950, '#17181c'), (1000, '#111215')]
def ramp(i):
    for (a, ca), (b, cb) in zip(ANCHORS, ANCHORS[1:]):
        if a <= i <= b: return mix(ca, cb, (i - a) / (b - a))

# DSH's brand scale -> Narwhal teal; its blue scale -> the code-route violet.
TEAL = {50: '#e8fbfb', 100: '#c9f4f4', 200: '#9ee9e9', 300: '#6fdddd', 400: '#52d7d7', 450: '#47d4d5',
        500: '#3ed2d3', 600: '#22a9ab', 800: '#145e60', 900: '#173638'}
VIOLET = {50: '#f3f0ff', 75: '#ebe6ff', 100: '#e2dbff', 300: '#c4b8ff', 400: '#b2a4ff', 450: '#a99aff',
          500: '#a594ff', 600: '#8574e0', 800: '#3f3770', 900: '#2a2645', 950: '#1e1b33'}

def name(scale, s): return f'--dsw-static-{scale}-{s:02d}' if s == 0 else f'--dsw-static-{scale}-{s}'
t = {}
for s in [0, 50, 55, 60, 75, 90, 100, 150, 200, 300, 310, 400, 500, 600, 700, 750, 800, 850, 875, 900, 950, 1000]:
    t[name('neutral-bluish', s)] = ramp(s)
for s in [0, 50, 100, 150, 200, 250, 300, 400, 500, 550, 600, 700, 800, 850, 900, 1000]:
    t[name('neutral', s)] = ramp(s)
for s, v in TEAL.items(): t[f'--dsw-static-deepseek-{s}'] = v
for s, v in VIOLET.items(): t[f'--dsw-static-blue-{s}'] = v
t.update({   # dark-mode alias tweaks
    '--dsw-alias-bg-base': '#17181c',
    '--dsw-alias-bg-layer-1': '#1e2025',
    '--dsw-alias-bg-layer-2': '#262a31',
    '--dsw-alias-bg-layer-3': '#2e323a',
    '--dsw-alias-brand-primary': '#3ed2d3',
    '--dsw-alias-brand-primary-invert': '#0c1415',
    '--dsw-alias-button-primary-fill': '#3ed2d3',
    '--dsw-alias-button-primary-hover': '#6fdddd',
    '--dsw-alias-label-primary-foreground': '#0c1415',
    '--dsw-alias-brand-primary-new-colorprimary-new-color': '#3ed2d3',
    '--dsw-alias-link': '#3ed2d3',
    '--dsw-alias-interactive-bg-hover': '#ffffff0d',
    '--dsw-alias-interactive-bg-active': '#ffffff17',
    '--dsw-alias-interactive-bg-hover-accent': '#3ed2d326',
    '--dsw-alias-bg-document-selection': '#3ed2d34d',
    '--dsw-alias-label-deep-diving': '#a594ff',
    '--dsw-alias-label-deep-diving-shimmer': '#d9d1ff',
    '--dsw-alias-markdown-inline-code': '#1f2227',
    '--dsw-alias-markdown-code-block': '#1f2227',
    '--dsw-alias-markdown-code-block-banner': '#262a30',
    '--dsw-alias-border-l1': '#2c3038',
    '--dsw-alias-border-l2': '#2c3038',
    '--dsw-alias-border-l3': '#353a43',
    '--dsw-alias-border-l4': '#3f444e',
    '--dsw-alias-scrollbar-bg-l1': '#2e323a',
    '--dsw-alias-scrollbar-bg-l2': '#2e323a',
    '--dsw-alias-scrollbar-hover-l1': '#4a505a',
    '--dsw-alias-scrollbar-hover-l2': '#4a505a',
    '--dsw-alias-bg-mask-drop': '#111215b3',
    '--dsw-font-family': '-apple-system, BlinkMacSystemFont, "SF Pro Text", "Inter", sans-serif',
    '--ds-font-family-code': 'ui-monospace, "SF Mono", Menlo, monospace',
})
TOKENS = {k: {'light': v, 'dark': v} for k, v in t.items()}

CSS = r"""
/* ============ Narwhal · Code: the chat's look, for the coding agent ============ */
:root {
  --n-bg: #17181c; --n-side: #1e2025; --n-hover: #272a31; --n-active: #2e323a;
  --n-text: #e6e8ec; --n-dim: #a3a9b4; --n-faint: #6f7682; --n-line: #2c3038;
  --n-bubble: #262a31; --n-code: #1f2227;
  --n-accent: #3ed2d3; --n-accent-soft: #173638; --n-ink: #0c1415;
  --n-violet: #a594ff; --n-violet-soft: #2a2645;
  --n-mono: ui-monospace, "SF Mono", Menlo, monospace;
}
html, body { background: var(--n-bg); color-scheme: dark; }
::selection { background: rgba(62,210,211,.3); }

/* sidebar */
[class*="_sidebarCol"] { background: var(--n-side) !important; box-shadow: inset -1px 0 0 var(--n-line); }
[class*="_sectionLabel"] { font-size: 12px !important; font-weight: 500 !important; color: var(--n-faint) !important; letter-spacing: 0; text-transform: none; }
button[class*="_newSession"] {
  background: var(--n-accent-soft) !important; color: var(--n-accent) !important; border: 0 !important;
  border-radius: 12px !important; font-weight: 600 !important; box-shadow: none !important;
}
button[class*="_newSession"]:hover { filter: brightness(1.12); }
[class*="_sessionRow"] { border-radius: 10px !important; }
[class*="_sessionRow"][class*="_selected"] { background: var(--n-active) !important; box-shadow: none; }
[class*="_projectRow"] [class*="_title"] { font-weight: 600; }

/* brand: logo, name, Code tag, and the way back to the chat */
.n-brand { display: inline-flex; align-items: center; gap: 8px; }
.n-word { font-weight: 650; font-size: 18px; letter-spacing: -.01em; color: var(--n-text); }
.n-tag { font: 600 10.5px/1 var(--n-mono); letter-spacing: .06em; text-transform: uppercase; color: var(--n-violet);
  background: var(--n-violet-soft); padding: 4px 6px; border-radius: 6px; }
#narwhal-chat {
  position: fixed; top: 10px; right: 14px; z-index: 2147483000; display: inline-flex; align-items: center; gap: 6px;
  height: 30px; padding: 0 12px 0 9px; border-radius: 999px; border: 1px solid var(--n-line);
  background: var(--n-side); color: var(--n-dim); font: 500 13px/1 -apple-system, sans-serif; cursor: pointer;
}
#narwhal-chat:hover { color: var(--n-text); background: var(--n-hover); }
#narwhal-chat svg { color: var(--n-accent); }

/* start screen */
[class*="_titleGroup"] > span:first-child {
  font-size: 30px !important; font-weight: 600 !important; letter-spacing: -.015em; color: var(--n-text) !important;
}
[class*="_previewBadge"] { display: none !important; }

/* composer */
[class*="_root"] > [class*="_card"] {
  background: var(--n-bg) !important; border: 1px solid var(--n-line) !important; border-radius: 24px !important;
  box-shadow: 0 1px 2px rgba(0,0,0,.3), 0 8px 28px rgba(0,0,0,.35) !important;
}
[class*="_root"] > [class*="_card"]:focus-within { border-color: color-mix(in srgb, var(--n-accent) 45%, var(--n-line)) !important; }
button[aria-label="Send message"] { background: var(--n-accent) !important; color: var(--n-ink) !important; box-shadow: none !important; }
button[aria-label="Send message"]:disabled { background: var(--n-active) !important; color: var(--n-faint) !important; }
button[aria-label="Stop generating"] { background: var(--n-text) !important; color: var(--n-bg) !important; box-shadow: none !important; }

/* readouts (tok/s, tokens, context) */
[class*="_pill"] { font-family: var(--n-mono) !important; color: var(--n-dim) !important; }

/* conversation */
[class*="_userStack"] [class*="_bubble"] { background: var(--n-bubble) !important; border: 0; border-radius: 18px !important; box-shadow: none; }
[class*="_markdown"] h1, [class*="_markdown"] h2, [class*="_markdown"] h3 { color: var(--n-text); font-weight: 650; }
[class*="_markdown"] a { color: var(--n-accent) !important; text-decoration-color: rgba(62,210,211,.4); }
[class*="_markdown"] li::marker { color: var(--n-faint); }
[class*="_markdown"] blockquote { border-left: 3px solid var(--n-line) !important; color: var(--n-dim); }
pre { background: var(--n-code) !important; border: 1px solid var(--n-line) !important; border-radius: 12px; }
code { font-family: var(--n-mono) !important; }
[class*="_markdown"] :not(pre) > code { background: var(--n-code) !important; border: 1px solid var(--n-line); border-radius: 6px; }
[class*="_fileLink"] { border-color: var(--n-line) !important; }

* { scrollbar-color: #2e323a transparent; }
*::-webkit-scrollbar-thumb { background: #2e323a; border-radius: 6px; }
*::-webkit-scrollbar-thumb:hover { background: #4a505a; }
"""

client = HERE / 'lib' / 'client.js'
src = (HERE / 'client.template.js').read_text()
src = (src.replace('/*TOKENS*/', json.dumps(TOKENS, indent='\t'))
          .replace('/*CSS*/', json.dumps(CSS))
          .replace('/*MARK*/', json.dumps(MARK)))
client.write_text(src)
(HERE / 'lib' / 'tokens.json').write_text(json.dumps(TOKENS, indent=2) + '\n')
print(f'wrote {client} ({len(TOKENS)} tokens, {len(CSS)} bytes css, mark {len(MARK["svg"])} bytes)')
