-- When touched: a start for anything that happens when a player walks into it.
-- Goes inside a part.
local Players = game:GetService("Players")

local part = script.Parent
local WAIT = 1 -- seconds before the same player counts again

local resting = {}

part.Touched:Connect(function(hit)
	local character = hit:FindFirstAncestorOfClass("Model")
	local player = character and Players:GetPlayerFromCharacter(character)
	if not player or resting[player] then
		return
	end
	resting[player] = true

	-- ↓ What should happen? Change this.
	print(player.Name .. " touched " .. part.Name)
	part.Color = Color3.fromHSV(math.random(), 0.7, 1)
	-- ↑

	task.wait(WAIT)
	resting[player] = nil
end)
