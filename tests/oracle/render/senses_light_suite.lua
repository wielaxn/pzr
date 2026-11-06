-- Entry script of the sight-by-light run: the conditions (sight option 2, standing, no god mode) in turn, then done.
Pz.suite = true
Pz.sightCfg = {
  { sight = 2, hour = 12, god = false, stance = "stand" },
  { sight = 2, hour = 12, god = false, stance = "stand", light = "bright" },
  { sight = 2, hour = 12, god = false, stance = "stand", light = "dusk" },
  { sight = 2, hour = 12, god = false, stance = "stand", light = "twilight" },
  { sight = 2, hour = 12, god = false, stance = "stand", light = "dark" },
  { sight = 2, hour = 12, god = false, stance = "stand", light = "dark", torch = true },
}
Pz.dofile("senses_light.lua")
Pz.done()
