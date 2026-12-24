
-- Gives a player something from a shop. False: with the reason it didn't.
local function handOver(player, humanoid, item, amount, keep)
	if WEAPONS[item] then
		if not giveWeapon(player, item, amount, RANGE[item]) then
			return false, "You have it already"
		end
		if keep then
			keepWeapon(player, item, amount, RANGE[item])
		end
	elseif item == "Health potion" then
		if humanoid.Health >= humanoid.MaxHealth then
			return false, "You are healthy"
		end
		humanoid.Health = math.min(humanoid.Health + amount, humanoid.MaxHealth)
	elseif item == "Shield" then
		addBonus(player, humanoid, "Health", amount)
	elseif item == "Speed shoes" then
		addBonus(player, humanoid, "Speed", amount / 5)
	elseif item == "Jump boots" then
		addBonus(player, humanoid, "Jump", amount)
	end
	return true
end
