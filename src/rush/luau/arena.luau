-- Battle Arena (RushStudio template)
-- Everyone against everyone. The first to reach the goal wins the round.
-- Knights fill the empty places, so it is fun alone and with friends.
-- Settings are this script's Attributes.
--@base
local arena = workspace:WaitForChild("Arena")
local part = arena:WaitForChild("Middle")
--@sounds
--@enemy
--@weapon
local spots = arena:WaitForChild("Spots"):GetChildren()
local folder = Instance.new("Folder")
folder.Name = "Knights"
folder.Parent = workspace

-- Knights in four colours: { name, size, offset, color, neon }.
local IRON, DARKIRON = Color3.fromRGB(176, 184, 200), Color3.fromRGB(92, 98, 114)
local function knight(color)
	return {
		{ "Body", Vector3.new(2.1, 2.1, 1.1), Vector3.new(0, 0.5, 0), color },
		{ "Plate", Vector3.new(1.7, 1.2, 0.3), Vector3.new(0, 0.9, -0.5), IRON },
		{ "Belt", Vector3.new(2.2, 0.35, 1.2), Vector3.new(0, -0.45, 0), Color3.fromRGB(104, 72, 46) },
		{ "Head", Vector3.new(1.35, 1.35, 1.35), Vector3.new(0, 2.25, 0), IRON },
		{ "Slit", Vector3.new(1, 0.22, 0.1), Vector3.new(0, 2.35, -0.66), INK },
		{ "Plume", Vector3.new(0.35, 1, 1.5), Vector3.new(0, 3.2, 0.2), color },
		{ "PadL", Vector3.new(1.1, 0.7, 1.3), Vector3.new(-1.45, 1.45, 0), IRON },
		{ "PadR", Vector3.new(1.1, 0.7, 1.3), Vector3.new(1.45, 1.45, 0), IRON },
		{ "ArmL", Vector3.new(0.8, 1.9, 0.8), Vector3.new(-1.45, 0.4, -0.1), DARKIRON },
		{ "ArmR", Vector3.new(0.8, 0.8, 1.9), Vector3.new(1.45, 0.7, -0.7), DARKIRON },
		{ "Shield", Vector3.new(1.9, 2.3, 0.3), Vector3.new(-1.5, 0.3, -0.9), color },
		{ "Boss", Vector3.new(0.7, 0.7, 0.2), Vector3.new(-1.5, 0.3, -1.1), Color3.fromRGB(250, 204, 90) },
		{ "Hilt", Vector3.new(0.9, 0.25, 0.4), Vector3.new(1.45, 1, -1.6), Color3.fromRGB(250, 204, 90) },
		{ "Blade", Vector3.new(0.25, 3, 0.5), Vector3.new(1.45, 2.5, -1.7), Color3.fromRGB(220, 230, 244) },
		{ "LegL", Vector3.new(0.9, 2, 0.95), Vector3.new(-0.55, -1.5, 0), DARKIRON },
		{ "LegR", Vector3.new(0.9, 2, 0.95), Vector3.new(0.55, -1.5, 0), DARKIRON },
	}
end
local COLORS = {
	["Red Knight"] = Color3.fromRGB(206, 58, 58),
	["Blue Knight"] = Color3.fromRGB(58, 104, 214),
	["Green Knight"] = Color3.fromRGB(62, 150, 86),
	["Gold Knight"] = Color3.fromRGB(224, 160, 52),
}
local NAMES = {}
for name, color in COLORS do
	LOOKS[name] = knight(color)
	table.insert(NAMES, name)
end
table.sort(NAMES)

local round, fighting, left = 0, false, 0
local function show(message)
	workspace:SetAttribute("Round", round)
	workspace:SetAttribute("Fighting", fighting)
	workspace:SetAttribute("TimeLeft", left)
	workspace:SetAttribute("Goal", setting("Goal", 10))
	if message then
		workspace:SetAttribute("Message", message)
		workspace:SetAttribute("MessageAt", os.clock())
	end
end

-- The place furthest from everyone else.
local function freeSpot()
	local best, room = spots[1], -1
	for _, spot in spots do
		local nearest = math.huge
		for _, player in Players:GetPlayers() do
			local root = player.Character and player.Character:FindFirstChild("HumanoidRootPart")
			if root then
				nearest = math.min(nearest, (root.Position - spot.Position).Magnitude)
			end
		end
		nearest = math.min(nearest, 60) + math.random() * 20
		if nearest > room then
			best, room = spot, nearest
		end
	end
	return best.Position
end

local function enter(player, character)
	local root = character:WaitForChild("HumanoidRootPart", 5)
	local humanoid = character:WaitForChild("Humanoid", 5)
	if not root or not humanoid then
		return
	end
	-- Whoever hit last gets the point.
	humanoid.Died:Once(function()
		if not fighting then
			return
		end
		local by = Players:GetPlayerByUserId(humanoid:GetAttribute("LastHitBy") or 0)
		if by and by ~= player then
			leaderstat(by, "Points", 0).Value += 1
		end
	end)
	task.wait(0.3)
	if fighting then
		local at = freeSpot() + Vector3.new(0, 4, 0)
		character:PivotTo(CFrame.lookAt(at, Vector3.new(part.Position.X, at.Y, part.Position.Z)))
	end
	player:WaitForChild("Backpack", 5)
	giveWeapon(player, "Sword", setting("SwordDamage", 34), RANGE.Sword)
end

local function join(player)
	leaderstat(player, "Points", 0)
	leaderstat(player, "Wins", 0)
	player.CharacterAdded:Connect(function(character)
		enter(player, character)
	end)
	if player.Character then
		enter(player, player.Character)
	end
end
Players.PlayerAdded:Connect(join)
for _, player in Players:GetPlayers() do
	task.spawn(join, player)
end

-- Keeps the arena full: as many knights as there are empty places.
local knights = 0
local function fill()
	local want = math.max(0, setting("Fighters", 5) - #Players:GetPlayers())
	while fighting and knights < want do
		knights += 1
		local name = NAMES[math.random(#NAMES)]
		local strong = 1 + 0.12 * (round - 1)
		runEnemy(name, freeSpot(), {
			Size = 1,
			Health = setting("KnightHealth", 80) * strong,
			Damage = setting("KnightDamage", 12) * strong,
			Speed = setting("KnightSpeed", 12),
			Sight = 400,
			Cooldown = 1.1,
			Reward = 1,
			Stat = "Points",
			CountStat = "",
			Folder = folder,
		}, function()
			knights -= 1
		end)
		task.wait(0.4)
	end
end

local function leader()
	local best, points, shared = nil, 0, false
	for _, player in Players:GetPlayers() do
		local mine = leaderstat(player, "Points", 0).Value
		if mine > points then
			best, points, shared = player, mine, false
		elseif mine == points and mine > 0 then
			shared = true
		end
	end
	return best, points, shared
end

while true do
	if #Players:GetPlayers() == 0 then
		task.wait(1)
		continue
	end
	for second = setting("Break", 8), 1, -1 do
		left = second
		show()
		task.wait(1)
	end
	round += 1
	fighting = true
	left = setting("RoundTime", 150)
	for _, player in Players:GetPlayers() do
		leaderstat(player, "Points", 0).Value = 0
		if player.Character then
			local at = freeSpot() + Vector3.new(0, 4, 0)
			player.Character:PivotTo(CFrame.lookAt(at, Vector3.new(part.Position.X, at.Y, part.Position.Z)))
			local humanoid = player.Character:FindFirstChildOfClass("Humanoid")
			if humanoid then
				humanoid.Health = humanoid.MaxHealth
			end
		end
	end
	show("Round " .. round .. ". First to " .. setting("Goal", 10) .. " wins!")
	playSound("Checkpoint")
	local best, points, shared
	while left > 0 do
		fill()
		task.wait(1)
		left -= 1
		show()
		best, points, shared = leader()
		if points >= setting("Goal", 10) then
			break
		end
	end
	fighting = false
	for _, model in folder:GetChildren() do
		local humanoid = model:FindFirstChildOfClass("Humanoid")
		if humanoid then
			humanoid:SetAttribute("LastHitBy", 0)
			humanoid.Health = 0
		end
	end
	if best and not shared then
		leaderstat(best, "Wins", 0).Value += 1
		show(best.DisplayName .. " wins the round!")
	else
		show("A draw! Nobody wins this one.")
	end
	playSound("Win")
	task.wait(4)
end
