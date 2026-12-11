# Local GSI diagnostic (development only)

The separate native probe accepts authenticated JSON POST requests on IPv4 loopback only. No raw payloads or Steam IDs are logged, no game input or memory access. It prints a known hero ID and the count of candidate grammar phrases when the hero changes. It does not yet switch a running recognizer.

Set an independently chosen secret of at least 16 characters as `ADA_GSI_TOKEN`, then run `ada-native-probe gsi 53000 120`. Make a private configuration file under `game/dota/cfg/gamestate_integration/gamestate_integration_ada.cfg` (adjust for actual installation) with the same secret:

```
"Ada local diagnostics"
{
  "uri" "http://127.0.0.1:53000/"
  "timeout" "2.0"
  "buffer" "0.1"
  "throttle" "0.2"
  "heartbeat" "1.0"
  "auth" { "token" "REPLACE_WITH_YOUR_SECRET" }
  "data" { "provider" "1" "map" "1" "player" "1" "hero" "1" }
}
```

Restart Dota if needed. No automatic editing of game settings. Receiver expires state after five seconds, requires playing and pre-game/in-progress state, known hero IDs, bounded headers/body and Content-Length (not chunked). Missing fields in a valid snapshot invalidate the hero; unauthorized traffic does not refresh it. The game may send different fields or heartbeat timings; verify locally. These checks do not prove player ownership, foreground focus, chat status, permissions, actual equipped abilities or command eligibility. Real GSI captures not yet verified.

References: https://github.com/xzion/dota2-gsi ; https://github.com/Daniel-EST/dota2gsipy ; https://docs.rs/dota-gsi/latest/dota/index.html .

Integrated mode: `grammar-mic <lib> <model> 120 --gsi-port 53000` (or `mic` for unrestricted decoding), token from environment as before. No simultaneous manual `--hero`. On any context revision the old decoder and pending audio are discarded, a replacement decoder is built against the same loaded model, and the final gate is reset. While state is unavailable no speech is interpreted. Diagnostics only. Real GSI/physical mic validation pending.

The Windows diagnostic independently checks foreground process and geometry; GSI alone cannot establish focus or chat visibility. Neither is currently a permission to emit input.
