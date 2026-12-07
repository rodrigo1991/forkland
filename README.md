# FORKLAND

A Contra-style run-and-gun for two players, set in the Falkland Islands.
The Red Falks army has seized the islands, and Andy (Sylvester Stallone) and
Rodrigo (Arnold Schwarzenegger) are the only two commandos crazy enough to take
them back.

Everything — pixel art, the stage backdrop, the chiptune soundtrack and every
sound effect — is generated in code. There are no asset files to ship.

## Run

```sh
cargo run
```

`F` / `F11` toggles borderless fullscreen, `Esc` leaves it.

## Controls

| Action | Player 1 | Player 2 | Controller |
| --- | --- | --- | --- |
| Move / aim | `WASD` | Arrow keys | Left stick / D-pad |
| Fire | `J` | `.` or right `Shift` | South / West / right trigger |
| Jump | `Space` | `/` | East |
| Pause | `P` | `P` | Start |

Menus: `A` / `D` (or left / right) changes the commando, `Space` / `J` /
`Start` deploys, `Enter` / a second pad's `Start` joins as Rodrigo for
two-player co-op. From the results screen, `Space` / `Start` / `R` retries.

## The mission

Fight right across Sea Lion Beach and the Costanera plateau. Runners, snipers,
turret cannons, attack dogs and war drones hold the island. Shoot the flying
capsules to pick up:

- **M** — machine gun (fast fire)
- **S** — spread gun (five-way shots)
- **L** — laser gun (piercing)
- **F** — chase missile (homing)

Losing a life resets you to the rifle. The stage ends when the Red Falks
gunship arrives: bring it down and the islands are free.

## Layout

All gameplay lives in `src/`:

- `main.rs` — app, plugins and frame ordering
- `state.rs` — title / briefing / play / results, pause, run scoping
- `input.rs` — keyboard and SDL gamepad bindings, rumble
- `art.rs` — every sprite, painted from ASCII grids and pixel canvases
- `audio.rs` — synthesized SFX and the looping stage march
- `level.rs` — terrain, enemy and weapon-pod placement, backdrop
- `physics.rs` — AABB movement and one-way platforms
- `player.rs` — movement, aiming, shooting, death and respawn
- `weapons.rs` — the five weapons and their shots
- `enemies.rs` — enemy AI and the flying weapon pods
- `boss.rs` — the gunship fight
- `combat.rs` — collisions, pickups and damage
- `fx.rs` — explosions, sparks and muzzle flashes
- `camera.rs` — right-only scrolling, shake, letterboxing, fullscreen
- `hud.rs` — title, briefing, HUD, pause and results screens
