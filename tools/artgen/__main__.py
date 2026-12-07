"""Regenerate every PNG in assets/ from code.

    python3 tools/artgen

Everything is deterministic (fixed seeds), so re-running produces identical
files. Requires numpy and Pillow.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import core  # noqa: E402
import fx  # noqa: E402
import humans  # noqa: E402
import machines  # noqa: E402
import stage  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets"))


def write(rel, img):
    path = os.path.join(ROOT, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    core.save(img, path)
    h, w = img.shape[:2]
    print(f"  {rel:34s} {w:5d} x {h:<4d}")


def sheet(rel, rows, cw, ch):
    for r, row in enumerate(rows):
        if len(row) < 8:
            raise SystemExit(f"{rel}: row {r} has {len(row)} frames, every animation needs at least 8")
    write(rel, core.sheet(rows, cw, ch))


def main():
    print(f"writing to {ROOT}")
    cell = humans.CELL
    sheet("sprites/andy.png", humans.commando_frames(humans.andy_style()), cell, cell)
    sheet("sprites/rodrigo.png", humans.commando_frames(humans.rodrigo_style()), cell, cell)
    sheet("sprites/soldier.png", humans.soldier_frames(humans.soldier_style()), cell, cell)
    sniper = humans.sniper_style()
    sheet("sprites/sniper.png", humans.sniper_frames(sniper), cell, cell)
    sheet("sprites/dog.png", machines.dog_frames(), machines.DOG_W, machines.DOG_H)
    sheet("sprites/drone.png", machines.drone_frames(), machines.DRONE_W, machines.DRONE_H)
    sheet("sprites/turret.png", machines.turret_frames(), machines.TURRET, machines.TURRET)
    sheet("sprites/gunship.png", machines.gunship_frames(), machines.HELI_W, machines.HELI_H)
    sheet("sprites/rotor.png", machines.rotor_frames(), machines.ROTOR_W, machines.ROTOR_H)
    sheet("sprites/pod.png", machines.pod_frames(), machines.POD_W, machines.POD_H)
    sheet("sprites/pickup.png", machines.pickup_frames(), machines.ICON, machines.ICON)
    sheet("sprites/projectiles.png", fx.projectile_frames(), fx.PROJ, fx.PROJ)
    sheet("fx/explosion.png", fx.explosion_frames(), fx.EXPLO, fx.EXPLO)
    sheet("fx/sparks.png", fx.spark_frames(), fx.SPARK, fx.SPARK)

    write("stage/sky.png", stage.sky())
    write("stage/far.png", stage.far_islands())
    write("stage/mid.png", stage.mid_jungle())
    write("stage/near.png", stage.near_jungle())
    sheet("stage/water.png", stage.water_frames(), stage.WATER_W, stage.WATER_H)
    write("stage/foreground.png", stage.foreground())
    sheet("stage/props.png", stage.props(), stage.PROP, stage.PROP)

    write("stage/terrain/cliff.png", stage.cliff_body())
    write("stage/terrain/cliff_left.png", stage.cliff_edge(True))
    write("stage/terrain/cliff_right.png", stage.cliff_edge(False))
    write("stage/terrain/grass.png", stage.grass_top())
    write("stage/terrain/grass_left.png", stage.grass_cap(True))
    write("stage/terrain/grass_right.png", stage.grass_cap(False))
    write("stage/terrain/stone.png", stage.stone_body())
    write("stage/terrain/stone_left.png", stage.stone_edge(True))
    write("stage/terrain/stone_right.png", stage.stone_edge(False))
    write("stage/terrain/steel.png", stage.steel_body())
    write("stage/terrain/steel_top.png", stage.steel_top())
    write("stage/terrain/steel_left.png", stage.steel_edge(True))
    write("stage/terrain/steel_right.png", stage.steel_edge(False))
    write("stage/terrain/ledge.png", stage.ledge())
    write("stage/terrain/ledge_left.png", stage.ledge_end(True))
    write("stage/terrain/ledge_right.png", stage.ledge_end(False))
    write("stage/terrain/bridge.png", stage.bridge())
    write("stage/terrain/bridge_post.png", stage.bridge_end())

    print("sniper muzzles (x, y up) per aim frame:", humans.sniper_muzzles(sniper))


if __name__ == "__main__":
    main()
