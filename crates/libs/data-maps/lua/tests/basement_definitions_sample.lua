-- pzr engine script (written for this project; not game material)
local basements = {
  --  old = { width=20, height=20, stairx=3, stairy=9, stairDir="N" },
  a_cellar = { width=5, height=6, stairx=1, stairy=2, stairDir="N" },
  b_cellar = { width=4, height=4, stairx=0, stairy=-1, stairDir="W" },
  c_cellar = { width=4, height=4, stairx=0, stairy=-1, stairDir="East" },
  broken = { width=4 },
}
local access = { ba_house = { width=2, height=1, stairx=0, stairy=0, stairDir="N" } }
local locations = {}
local api = Basements.getAPIv1()
api:addAccessDefinitions('Test, KY', access)
api:addBasementDefinitions('Test, KY', basements)
api:addSpawnLocations('Test, KY', locations)
