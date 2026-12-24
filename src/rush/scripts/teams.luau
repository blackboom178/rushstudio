-- Two teams: makes them and keeps them the same size.
-- Goes into ServerScriptService. Give a SpawnLocation the team's color and
-- switch off Neutral, and that team starts there.
local Players = game:GetService("Players")
local Teams = game:GetService("Teams")

local TEAMS = {
	{ "Red", BrickColor.new("Bright red") },
	{ "Blue", BrickColor.new("Bright blue") },
}

local list = {}
for _, info in TEAMS do
	local team = Teams:FindFirstChild(info[1]) or Instance.new("Team")
	team.Name = info[1]
	team.TeamColor = info[2]
	team.AutoAssignable = false
	team.Parent = Teams
	table.insert(list, team)
end

local function join(player)
	local smallest = list[1]
	for _, team in list do
		if #team:GetPlayers() < #smallest:GetPlayers() then
			smallest = team
		end
	end
	player.Neutral = false
	player.Team = smallest
end

Players.PlayerAdded:Connect(join)
for _, player in Players:GetPlayers() do
	if not player.Team then
		join(player)
	end
end
