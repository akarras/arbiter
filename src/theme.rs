//! Shared page chrome: color tokens, body/header/table styles, and link
//! styling. Used by the chart page (`chart::render`).

pub const CSS: &str = r#"
.viz-root{color-scheme:light;
--surface:#fcfcfb;--page:#f9f9f7;--text:#0b0b0b;--text-2:#52514e;--muted:#898781;--grid:#e1e0d9;--axis:#c3c2b7;--border:rgba(11,11,11,.10);
--good:#0ca30c;--bad:#d03b3b;--series-1:#2a78d6;--series-2:#eb6834;--series-3:#1baf7a;--series-4:#eda100;--series-5:#e87ba4;--series-6:#008300;--series-7:#4a3aa7;--series-8:#e34948}
@media (prefers-color-scheme:dark){:root:where(:not([data-theme="light"])) .viz-root{color-scheme:dark;
--surface:#1a1a19;--page:#0d0d0d;--text:#fff;--text-2:#c3c2b7;--muted:#898781;--grid:#2c2c2a;--axis:#383835;--border:rgba(255,255,255,.10);
--good:#0ca30c;--bad:#d03b3b;--series-1:#3987e5;--series-2:#d95926;--series-3:#199e70;--series-4:#c98500;--series-5:#d55181;--series-6:#008300;--series-7:#9085e9;--series-8:#e66767}}
:root[data-theme="dark"] .viz-root{color-scheme:dark;
--surface:#1a1a19;--page:#0d0d0d;--text:#fff;--text-2:#c3c2b7;--muted:#898781;--grid:#2c2c2a;--axis:#383835;--border:rgba(255,255,255,.10);
--good:#0ca30c;--bad:#d03b3b;--series-1:#3987e5;--series-2:#d95926;--series-3:#199e70;--series-4:#c98500;--series-5:#d55181;--series-6:#008300;--series-7:#9085e9;--series-8:#e66767}
html,body{margin:0}
body{font-family:system-ui,-apple-system,"Segoe UI",sans-serif;font-size:14px;line-height:1.4}
.viz-root{background:var(--page);color:var(--text);min-height:100vh;padding:24px 24px 72px;box-sizing:border-box}
.viz-root>*{max-width:1280px;margin-left:auto;margin-right:auto}
header h1{font-size:24px;line-height:1.2;font-weight:650;letter-spacing:-.01em;margin:0 0 4px;overflow-wrap:anywhere}
.meta{color:var(--text-2);margin:0 0 16px}
a{color:var(--series-1)}
:focus-visible{outline:2px solid var(--series-1);outline-offset:2px}
@media (max-width:600px){.viz-root{padding:16px 12px 72px}}
"#;
