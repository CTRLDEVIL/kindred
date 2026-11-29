pub const MANIFEST_HELP: &str =
    "kindred_release manifest: write the manifest.json the launcher reads

usage: kindred_release manifest --out <file> --channel <name> --version <text>
         --commit <sha> --commit-time <unix seconds>
         [--changes <file.toml>] [--launcher-folder <name>]
         --file <spec> [--file <spec> ...]

--file <spec> is <kind>:<platform>[:<game>]=<path>
  kind      launcher, hook or binary
  platform  windows, linux, ...
  game      game id, for game payload files
  The manifest lists the file under its file name, with its size and sha256.
  --launcher-folder <name> lists launcher files as <name>/<file name>.
  example: --file hook:windows:dishonored=target/dishonored_together.dll

--changes <file.toml> lists the release notes, one table per change:
  [[change]]
  kind = \"feature\"      # feature, fix, perf or other
  text = \"Free roam\"
  link = \"https://example.invalid/42\"   # optional, https only

The manifest gets changes_schema 1. Signing is the separate sign step.
";
