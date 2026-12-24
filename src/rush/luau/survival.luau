-- Survival (RushStudio template)
-- Days are calm: chop trees for wood. At night slimes come out of the forest.
-- Stay near the campfire to heal; it needs wood to keep burning.
-- Settings are this script's Attributes.

local Players = game:GetService("Players")
local Lighting = game:GetService("Lighting")
local RunService = game:GetService("RunService")

local function setting(name, default)
	local v = script:GetAttribute(name)
	return if v == nil then default else v
end
--@sounds

local camp = workspace:WaitForChild("Camp")
local flame = camp:WaitForChild("Flame")
local light = flame:WaitForChild("Light")
local sign = camp:WaitForChild("FireSign")
local trees = workspace:WaitForChild("Trees")
local slimes = Instance.new("Folder")
slimes.Name = "Slimes"
slimes.Parent = workspace

local fuel = setting("StartFuel", 60)
local night = 0
local isNight = false

local function stat(player, name, start)
	local stats = player:FindFirstChild("leaderstats") or Instance.new("Folder")
	stats.Name = "leaderstats"
	stats.Parent = player
	local v = stats:FindFirstChild(name)
	if not v then
		v = Instance.new("IntValue")
		v.Name = name
		v.Value = start or 0
		v.Parent = stats
	end
	return v
end

local function join(player)
	stat(player, "Wood")
	stat(player, "Nights")
	stat(player, "Slimes")
end
Players.PlayerAdded:Connect(join)
for _, player in Players:GetPlayers() do
	join(player)
end

-- Chopping: hold the prompt on a tree. It grows back after a while.
for _, tree in trees:GetChildren() do
	local trunk = tree:WaitForChild("Trunk")
	local prompt = Instance.new("ProximityPrompt")
	prompt.ActionText = "Chop"
	prompt.ObjectText = "Tree"
	prompt.HoldDuration = 0.8
	prompt.MaxActivationDistance = 9
	prompt.Parent = trunk
	prompt.Triggered:Connect(function(player)
		playSound("Smash", trunk)
		stat(player, "Wood").Value += setting("WoodPerTree", 3)
		prompt.Enabled = false
		local looks = {}
		for _, part in tree:GetDescendants() do
			if part:IsA("BasePart") then
				looks[part] = { part.Transparency, part.CanCollide }
				part.Transparency = 1
				part.CanCollide = false
			end
		end
		task.wait(setting("TreeRegrow", 40))
		for part, look in looks do
			part.Transparency, part.CanCollide = look[1], look[2]
		end
		prompt.Enabled = true
	end)
end

local feed = Instance.new("ProximityPrompt")
feed.ActionText = "Add wood"
feed.ObjectText = "Campfire"
feed.HoldDuration = 0.3
feed.Parent = camp:WaitForChild("FireBase")
feed.Triggered:Connect(function(player)
	local wood = stat(player, "Wood")
	if wood.Value > 0 then
		wood.Value -= 1
		playSound("Boost", flame)
		fuel = math.min(fuel + setting("FuelPerWood", 12), 180)
	end
end)

local function spawnSlime()
	local angle = math.random() * math.pi * 2
	local far = setting("SpawnDistance", 90)
	local slime = Instance.new("Part")
	slime.Name = "Slime"
	slime.Size = Vector3.new(4, 3.2, 4)
	slime.Color = Color3.fromRGB(94, 214, 120)
	slime.Material = Enum.Material.SmoothPlastic
	slime.Transparency = 0.15
	slime.CanCollide = false
	slime.Anchored = true
	slime.Position = Vector3.new(math.cos(angle) * far, 2, math.sin(angle) * far)
	slime:SetAttribute("Health", setting("SlimeHealth", 60) + night * 10)
	slime.Parent = slimes
end

local function nearest(position)
	local best, root, distance = nil, nil, math.huge
	for _, player in Players:GetPlayers() do
		local character = player.Character
		local humanoid = character and character:FindFirstChildOfClass("Humanoid")
		local part = character and character:FindFirstChild("HumanoidRootPart")
		if humanoid and part and humanoid.Health > 0 then
			local d = (part.Position - position).Magnitude
			if d < distance then
				best, root, distance = humanoid, part, d
			end
		end
	end
	return best, root, distance
end

local clock = 0
RunService.Heartbeat:Connect(function(dt)
	clock += dt
	for _, slime in slimes:GetChildren() do
		if slime:GetAttribute("Health") <= 0 then
			local at = Instance.new("Attachment")
			at.Parent = workspace.Terrain
			at.WorldPosition = slime.Position
			game:GetService("Debris"):AddItem(at, 3)
			playSound("Pop", at)
			slime:Destroy()
			continue
		end
		local humanoid, root, distance = nearest(slime.Position)
		if not root then
			continue
		end
		local flat = Vector3.new(root.Position.X - slime.Position.X, 0, root.Position.Z - slime.Position.Z)
		local step = if flat.Magnitude > 2 then flat.Unit * setting("SlimeSpeed", 11) * dt else Vector3.zero
		local hop = math.abs(math.sin(clock * 5 + slime.Position.X))
		local at = slime.Position + step
		slime.CFrame = CFrame.lookAlong(Vector3.new(at.X, 1.6 + hop * 2, at.Z), if flat.Magnitude > 0.1 then flat.Unit else Vector3.zAxis)
		if distance < 4.5 and clock - (slime:GetAttribute("Bit") or 0) > 1 then
			slime:SetAttribute("Bit", clock)
			playSound("Hurt", root)
			humanoid:TakeDamage(setting("SlimeDamage", 12))
		end
	end
end)

-- Fire: burns down, warms whoever is close.
task.spawn(function()
	while true do
		task.wait(1)
		fuel = math.max(fuel - 1, 0)
		local lit = fuel > 0
		flame.Transparency = if lit then 0 else 1
		light.Enabled = lit
		light.Range = 20 + math.min(fuel, 60) * 0.5
		sign.Label.Text.Text = if lit then "Campfire: " .. fuel .. " s" else "The fire is out. Add wood!"
		for _, player in Players:GetPlayers() do
			local character = player.Character
			local root = character and character:FindFirstChild("HumanoidRootPart")
			local humanoid = character and character:FindFirstChildOfClass("Humanoid")
			if lit and root and humanoid and humanoid.Health > 0 and (root.Position - flame.Position).Magnitude < 16 then
				humanoid.Health = math.min(humanoid.Health + 5, humanoid.MaxHealth)
			end
		end
	end
end)

-- Day and night.
while true do
	local day = setting("DayLength", 60)
	for i = 0, 100 do
		Lighting.ClockTime = 7 + 11 * i / 100
		task.wait(day / 100)
	end
	night += 1
	isNight = true
	workspace:SetAttribute("Night", night)
	local length = setting("NightLength", 45)
	local waves = 3 + night * 2
	for i = 0, 100 do
		Lighting.ClockTime = (18.5 + 11.5 * i / 100) % 24
		if i % math.max(math.floor(80 / waves), 1) == 0 and i <= 80 then
			spawnSlime()
		end
		task.wait(length / 100)
	end
	isNight = false
	slimes:ClearAllChildren()
	for _, player in Players:GetPlayers() do
		stat(player, "Nights").Value += 1
	end
end
