local recent = {}

part.Touched:Connect(function(hit)
	local player = playerFromHit(hit)
	if not player or recent[player] then
		return
	end
	recent[player] = true
	local own = string.match(tostring(setting("OwnId", "")), "%d+")
	if own then
		SOUNDS.Own = { "rbxassetid://" .. own, 1, 0.7 }
		playSound("Own")
	else
		playSound(setting("Effect", "Coin"))
	end
	task.wait(setting("Cooldown", 1))
	recent[player] = nil
end)
