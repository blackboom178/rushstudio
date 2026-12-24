-- Leaderboard: gives every player scores at the top right.
-- Goes into ServerScriptService.
local Players = game:GetService("Players")

-- Change these. The number is what a new player starts with.
local SCORES = {
	{ "Coins", 0 },
	{ "Level", 1 },
}

local function setUp(player)
	local folder = player:FindFirstChild("leaderstats") or Instance.new("Folder")
	folder.Name = "leaderstats"
	for _, score in SCORES do
		if not folder:FindFirstChild(score[1]) then
			local value = Instance.new("IntValue")
			value.Name = score[1]
			value.Value = score[2]
			value.Parent = folder
		end
	end
	folder.Parent = player
end

Players.PlayerAdded:Connect(setUp)
for _, player in Players:GetPlayers() do
	setUp(player)
end
