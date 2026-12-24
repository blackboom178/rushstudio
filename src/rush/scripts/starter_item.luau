-- Starter item: everyone gets a copy of a tool each time they appear.
-- Goes into ServerScriptService. Put the tool into ServerStorage first and
-- write its name here.
local Players = game:GetService("Players")
local ServerStorage = game:GetService("ServerStorage")

local TOOL = "Sword"

local function give(player)
	local tool = ServerStorage:FindFirstChild(TOOL)
	local bag = player:WaitForChild("Backpack", 10)
	if not tool then
		warn("Starter item: there is no tool called " .. TOOL .. " in ServerStorage.")
	elseif bag and not bag:FindFirstChild(TOOL) then
		tool:Clone().Parent = bag
	end
end

local function watch(player)
	player.CharacterAdded:Connect(function()
		give(player)
	end)
	if player.Character then
		give(player)
	end
end
Players.PlayerAdded:Connect(watch)
for _, player in Players:GetPlayers() do
	task.spawn(watch, player)
end
