local taken = false
local looks = {}

part.Touched:Connect(function(hit)
	local player, humanoid = playerFromHit(hit)
	if taken or not player or humanoid.Health >= humanoid.MaxHealth then
		return
	end
	taken = true
	humanoid.Health = math.min(humanoid.Health + setting("Heal", 40), humanoid.MaxHealth)
	playSound("Heal")
	-- Hide it, and everything stuck to it, until it comes back.
	local all = part:GetDescendants()
	table.insert(all, part)
	for _, p in all do
		if p:IsA("BasePart") then
			looks[p] = p.Transparency
			p.Transparency = 1
		end
	end
	task.wait(setting("RespawnTime", 15))
	for p, clear in looks do
		p.Transparency = clear
	end
	taken = false
end)
