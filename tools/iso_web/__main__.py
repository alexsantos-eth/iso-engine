"""The command: `python3 -m iso_web build | serve`. See docs/DEPLOYMENT.md."""
import argparse
import functools
import subprocess
import sys
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from .build import build
from .config import read_config


class Handler(SimpleHTTPRequestHandler):
    """Serves a folder to this computer, and tells the browser to always ask again."""

    extensions_map = {**SimpleHTTPRequestHandler.extensions_map, ".wasm": "application/wasm", ".js": "text/javascript"}

    def end_headers(self):
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()


def server(folder, port):
    """A server of `folder` that only this computer reaches."""
    return ThreadingHTTPServer(("127.0.0.1", port), functools.partial(Handler, directory=str(folder)))


def run_build(args):
    sizes = build(read_config(args.config), Path(args.config).parent, args.out)
    print(f"{args.out}: {len(sizes)} files, {sum(sizes.values()) / 1e6:.1f} MB")


def run_serve(args):
    with server(args.folder, args.port) as http:
        print(f"http://127.0.0.1:{http.server_port}", flush=True)
        try:
            http.serve_forever()
        except KeyboardInterrupt:
            pass


def main(argv=None):
    parser = argparse.ArgumentParser(prog="iso_web", description="From the .wasm of a game to a website.")
    commands = parser.add_subparsers(required=True)

    command = commands.add_parser("build", help="puts the site together")
    command.add_argument("config", help="JSON file with the settings of the site")
    command.add_argument("--out", default="dist", help="folder of the site, which is made anew")
    command.set_defaults(run=run_build)

    command = commands.add_parser("serve", help="opens a site on this computer")
    command.add_argument("folder", nargs="?", default="dist")
    command.add_argument("--port", type=int, default=8080)
    command.set_defaults(run=run_serve)

    args = parser.parse_args(argv)
    try:
        args.run(args)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        sys.exit(f"iso_web: {error}")


if __name__ == "__main__":
    main()
