-- Open World (RushStudio template)
-- Walk into a place to discover it, and find the relic hidden at each one.
-- Every part in Workspace.Places is a place: its name is what players see.

local Players = game:GetService("Players")
local Lighting = game:GetService("Lighting")
local places = workspace:WaitForChild("Places")
local relics = workspace:WaitForChild("Relics")

local function setting(name, default)
	local v = script:GetAttribute(name)
	return if v == nil then default else v
end
--@sounds
local function stat(player, name)
	local stats = player:FindFirstChild("leaderstats") or Instance.new("Folder")
	stats.Name = "leaderstats"
	stats.Parent = player
	local v = stats:FindFirstChild(name)
	if not v then
		v = Instance.new("IntValue")
		v.Name = name
		v.Parent = stats
	end
	return v
end

local function say(player, title, text)
	player:SetAttribute("NoticeTitle", title)
	player:SetAttribute("NoticeText", text)
	player:SetAttribute("NoticeAt", os.clock())
end

local found = {}
local function join(player)
	found[player] = {}
	stat(player, "Places")
	stat(player, "Relics")
end
Players.PlayerAdded:Connect(join)
for _, player in Players:GetPlayers() do
	join(player)
end
Players.PlayerRemoving:Connect(function(player)
	found[player] = nil
end)

for _, relic in relics:GetChildren() do
	relic.Touched:Connect(function(hit)
		local model = hit:FindFirstAncestorOfClass("Model")
		local player = model and Players:GetPlayerFromCharacter(model)
		if not player or not found[player] or found[player][relic] then
			return
		end
		found[player][relic] = true
		playSound("Win", hit)
		stat(player, "Relics").Value += 1
		say(player, "Relic found", stat(player, "Relics").Value .. " of " .. #relics:GetChildren())
	end)
end

task.spawn(function()
	while true do
		local dt = task.wait()
		for _, relic in relics:GetChildren() do
			relic.CFrame *= CFrame.Angles(0, dt * 1.5, 0)
		end
	end
end)

-- Checking distance on the server works wherever the player comes from.
task.spawn(function()
	while true do
		task.wait(0.5)
		for player, seen in found do
			local character = player.Character
			local root = character and character:FindFirstChild("HumanoidRootPart")
			if root then
				for _, place in places:GetChildren() do
					local flat = Vector3.new(root.Position.X - place.Position.X, 0, root.Position.Z - place.Position.Z)
					if not seen[place] and flat.Magnitude < (place:GetAttribute("Radius") or 40) then
						seen[place] = true
						playSound("Checkpoint", root)
						stat(player, "Places").Value += 1
						say(player, place.Name, "Discovered")
					end
				end
			end
		end
	end
end)

while true do
	local dt = task.wait(0.1)
	Lighting.ClockTime = (Lighting.ClockTime + dt * (script:GetAttribute("HoursPerSecond") or 0.03)) % 24
end
