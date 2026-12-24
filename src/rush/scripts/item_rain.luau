-- Item rain: drops things to pick up around the map.
-- Goes into ServerScriptService. Whoever touches one gets a point.
local Debris = game:GetService("Debris")
local Players = game:GetService("Players")

local SCORE = "Coins"
local EVERY = 2 -- seconds
local AREA = 60 -- studs each way from the middle
local HEIGHT = 50
local STAYS = 25 -- seconds

local function give(player)
	local stats = player:FindFirstChild("leaderstats") or Instance.new("Folder")
	stats.Name = "leaderstats"
	stats.Parent = player
	local score = stats:FindFirstChild(SCORE) or Instance.new("IntValue")
	score.Name = SCORE
	score.Parent = stats
	score.Value += 1
end

while true do
	task.wait(EVERY)
	local item = Instance.new("Part")
	item.Name = "Drop"
	item.Shape = Enum.PartType.Ball
	item.Size = Vector3.new(2, 2, 2)
	item.Color = Color3.fromRGB(250, 204, 21)
	item.Material = Enum.Material.Neon
	item.Position = Vector3.new(math.random(-AREA, AREA), HEIGHT, math.random(-AREA, AREA))
	item.Parent = workspace
	Debris:AddItem(item, STAYS)
	local taken = false
	item.Touched:Connect(function(hit)
		local player = hit.Parent and Players:GetPlayerFromCharacter(hit.Parent)
		if player and not taken then
			taken = true
			item:Destroy()
			give(player)
		end
	end)
end
