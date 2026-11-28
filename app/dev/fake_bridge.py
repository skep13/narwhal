"""A stand-in for Marina's bridge, for trying the Narwhal apps without lab3.

It runs the real bridge app (server/marina_server.py from the marina repo)
with the real Narwhal session store, but replies come from a fake model that
streams a canned answer slowly. It also serves the chat page at / so it can
be opened in a browser.

    ~/marina/.venv/bin/python dev/fake_bridge.py [port] [data-dir]
"""

import sys
import time
from pathlib import Path
from types import SimpleNamespace as NS

MARINA = Path.home() / "marina" / "server"
sys.path.insert(0, str(MARINA))

import uvicorn  # noqa: E402
from fastapi.responses import HTMLResponse  # noqa: E402

import marina_server  # noqa: E402
from process import narwhal_sessions as ns  # noqa: E402

PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 8799
DATA = Path(sys.argv[2]) if len(sys.argv) > 2 else Path("/tmp/narwhal-fake")
DATA.mkdir(parents=True, exist_ok=True)
UI = Path(__file__).resolve().parents[1] / "ui" / "index.html"

ANSWER = {
    "narwhal": "Start with what's listening.\n\n```bash\nnmap -sV -T4 10.0.4.0/24\n```\n\n"
               "Then **enumerate** each service you find, and note anything that allows "
               "*anonymous* access.",
    "forge": "Here's a tidier version:\n\n```python\ndef scan(host, ports):\n"
             "    return [p for p in ports if is_open(host, p)]\n```\n\nIt reads the same, with no "
             "side effects in the loop.",
}


class FakeModel:
    def __init__(self):
        self.chat = NS(completions=NS(create=self.create))

    def create(self, model, messages, stream, **_):
        def gen():
            for w in "Reading the question and planning the steps.".split(" "):
                time.sleep(0.05)
                yield NS(choices=[NS(delta=NS(content=None, reasoning_content=w + " ", model_extra={}))])
            for w in ANSWER.get(model, "Done.").split(" "):
                time.sleep(0.04)
                yield NS(choices=[NS(delta=NS(content=w + " ", reasoning_content=None, model_extra={}))])
            yield NS(choices=[], usage=NS(prompt_tokens=sum(len(m["content"]) for m in messages) // 4,
                                          completion_tokens=60),
                     model_extra={"timings": {"predicted_per_second": 26.5}})
        return gen()


hub = ns.Hub(path=DATA / "narwhal.db", client=FakeModel())
marina_server._narwhal_hub = lambda: hub


@marina_server.app.get("/", include_in_schema=False)
def page():
    return HTMLResponse(UI.read_text(encoding="utf-8"))


if __name__ == "__main__":
    print(f"fake bridge on http://127.0.0.1:{PORT} (data in {DATA})", flush=True)
    uvicorn.run(marina_server.app, host="127.0.0.1", port=PORT, log_level="warning")
