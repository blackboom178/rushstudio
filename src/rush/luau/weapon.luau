local recent = {}

part.Touched:Connect(function(hit)
	local player = playerFromHit(hit)
	if not player or recent[player] then
		return
	end
	recent[player] = true
	local kind = setting("Weapon", "Sword")
	local damage = setting("Damage", 25)
	giveWeapon(player, kind, damage, RANGE[kind])
	if setting("Keep", true) then
		keepWeapon(player, kind, damage, RANGE[kind])
	end
	task.wait(1)
	recent[player] = nil
end)
