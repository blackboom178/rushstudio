-- Loot table: picks something at random, rare things less often.
-- Goes into ReplicatedStorage. Use it from a server script:
--   local Loot = require(game.ReplicatedStorage.LootTable)
--   local prize = Loot.pick({ Common = 70, Rare = 25, Legendary = 5 })
local LootTable = {}

local random = Random.new()

-- `chances`: a name and how likely it is. They don't have to add up to 100.
function LootTable.pick(chances: { [string]: number }): string?
	local whole = 0
	for _, chance in chances do
		whole += chance
	end
	local at = random:NextNumber() * whole
	for name, chance in chances do
		at -= chance
		if at < 0 then
			return name
		end
	end
	return next(chances)
end

-- How likely one of them is, from 0 to 100, to show to players.
function LootTable.chance(chances: { [string]: number }, name: string): number
	local whole = 0
	for _, chance in chances do
		whole += chance
	end
	return if whole > 0 then (chances[name] or 0) / whole * 100 else 0
end

return LootTable
