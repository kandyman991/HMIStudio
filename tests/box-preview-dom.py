"""Run against a local Vite frontend and the Rust emitter's signed Box fixture."""
import argparse
import hashlib
import json
import zipfile
from pathlib import Path

from playwright.sync_api import sync_playwright


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture", type=Path)
    parser.add_argument("--url", default="http://127.0.0.1:1420")
    parser.add_argument("--chromium", help="Use an installed Chromium executable")
    args = parser.parse_args()
    digest = hashlib.sha256(args.fixture.read_bytes()).hexdigest()
    assert digest == "044023d8a87638c4b7e82afc5444f137697b6e1350b6671e90fea84ee334e27e", digest
    with zipfile.ZipFile(args.fixture) as archive:
        project = json.loads(archive.read("project.json"))

    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=args.chromium)
        page = browser.new_page(viewport={"width": 1800, "height": 1000})
        # Supply the native snapshot to the production React entry point.
        page.add_init_script("""
            window.__TAURI_INTERNALS__ = {invoke: async command => {
                if (command !== 'engineering_request') throw Error(command);
                return {generation: 1, response: {response: 'snapshot'}, snapshot: {
                    revision: 1, status: {dirty: false, errorCount: 0, warningCount: 0},
                    diagnostics: [], project: PROJECT
                }};
            }};
        """.replace("PROJECT", json.dumps(project)))
        page.goto(args.url)
        art = page.locator(".artboard")
        art.locator('[data-node-id="n-centered-badge"]').wait_for()
        boxes = art.evaluate("""art => {
            const root = art.querySelector('[data-node-id]').getBoundingClientRect();
            const zoom = art.getBoundingClientRect().width / art.offsetWidth;
            return Object.fromEntries([...art.querySelectorAll('[data-node-id]')].map(node => {
                const r = node.getBoundingClientRect();
                let left=r.left, top=r.top, right=r.right, bottom=r.bottom;
                for (let parent=node.parentElement; parent && art.contains(parent); parent=parent.parentElement) {
                    if (getComputedStyle(parent).overflow !== "hidden") continue;
                    const clip=parent.getBoundingClientRect();
                    left=Math.max(left,clip.left); top=Math.max(top,clip.top);
                    right=Math.min(right,clip.right); bottom=Math.min(bottom,clip.bottom);
                }
                return [node.dataset.nodeId, [(left-root.x)/zoom, (top-root.y)/zoom,
                    Math.max(0,right-left)/zoom, Math.max(0,bottom-top)/zoom]];
            }));
        }""")
        browser.close()
    expected_boxes = {
        "n-box-root": [0, 0, 600, 400],
        "n-bg-panel": [20, 20, 560, 360],
        "n-abs-layer": [150, 100, 300, 200],
        "n-abs-a": [165, 125, 90, 50],
        "n-abs-b": [310, 210, 110, 40],
        "n-abs-overflow": [390, 270, 60, 30],
        "n-centered-badge": [260, 160, 80, 80],
    }
    assert boxes.keys() == expected_boxes.keys(), boxes.keys()
    for node, expected in expected_boxes.items():
        assert max(abs(a-b) for a, b in zip(boxes[node], expected, strict=True)) <= 0.1, boxes[node]
    print(json.dumps(boxes, indent=2))


if __name__ == "__main__":
    main()
