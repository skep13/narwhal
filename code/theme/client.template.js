// Generated into lib/client.js by build.py — edit this template or build.py, not lib/client.js.
window.__ModuleLoader__.load({
	id: "dsh-narwhal-theme",
	factory: (require) => {
		var module = { exports: {} };
		var exports = module.exports;
		Object.defineProperty(exports, Symbol.toStringTag, { value: "Module" });
		const { jsx, jsxs } = require("react/jsx-runtime");

		const TOKENS = /*TOKENS*/;
		const CSS = /*CSS*/;
		// The narwhal logo, read from the chat page (app/ui/index.html) by build.py.
		const MARK = /*MARK*/;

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
