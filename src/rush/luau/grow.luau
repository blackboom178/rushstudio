-- Grow a Character (RushStudio template)
-- Eat food to grow. Bigger players can eat smaller ones, but they also move
-- slower. Settings are this script's Attributes.

local Players = game:GetService("Players")
local foods = workspace:WaitForChild("Food")
local arena = script:GetAttribute("ArenaRadius") or 110

local function setting(name, default)
	local v = script:GetAttribute(name)
	return if v == nil then default else v
end
--@sounds

local function sizeOf(player)
	return player:GetAttribute("Size") or 1
end

local function resize(player)
	local character = player.Character
	local humanoid = character and character:FindFirstChildOfClass("Humanoid")
	if not humanoid then
		return
	end
	local size = sizeOf(player)
	character:ScaleTo(size)
	humanoid.WalkSpeed = math.max(setting("StartSpeed", 26) / size ^ 0.35, 12)
	humanoid.UseJumpPower = true
	humanoid.JumpPower = 50 * size ^ 0.3
	player.leaderstats.Size.Value = math.floor(size * 100)
end

local function grow(player, amount)
	player:SetAttribute("Size", math.min(sizeOf(player) + amount, setting("MaxSize", 12)))
	resize(player)
end

local function onCharacter(player, character)
	player:SetAttribute("Size", 1)
	character:WaitForChild("Humanoid")
	task.wait()
	resize(player)
	local root = character:WaitForChild("HumanoidRootPart")
	root.Touched:Connect(function(hit)
		local model = hit:FindFirstAncestorOfClass("Model")
		local other = model and Players:GetPlayerFromCharacter(model)
		local prey = other and other ~= player and other.Character:FindFirstChildOfClass("Humanoid")
		if prey and prey.Health > 0 and sizeOf(player) > sizeOf(other) * 1.25 then
			prey.Health = 0
			playSound("Squish", root)
			player.leaderstats.Eaten.Value += 1
			grow(player, sizeOf(other) * 0.4)
		end
	end)
end

local function join(player)
	local stats = Instance.new("Folder")
	stats.Name = "leaderstats"
	for _, name in { "Size", "Eaten" } do
		local v = Instance.new("IntValue")
		v.Name = name
		v.Parent = stats
	end
	stats.Parent = player
	player.CharacterAdded:Connect(function(character)
		onCharacter(player, character)
	end)
	if player.Character then
		task.spawn(onCharacter, player, player.Character)
	end
end
Players.PlayerAdded:Connect(join)
for _, player in Players:GetPlayers() do
	join(player)
end

for _, food in foods:GetChildren() do
	food.Touched:Connect(function(hit)
		local model = hit:FindFirstAncestorOfClass("Model")
		local player = model and Players:GetPlayerFromCharacter(model)
		if not player or food.Transparency == 1 or not player:FindFirstChild("leaderstats") then
			return
		end
		food.Transparency = 1
		playSound("Pop", hit)
		grow(player, food:GetAttribute("Feeds") or 0.05)
		task.wait(setting("FoodRespawn", 5))
		local angle, far = math.random() * math.pi * 2, math.sqrt(math.random()) * arena
		food.Position = Vector3.new(math.cos(angle) * far, food.Position.Y, math.sin(angle) * far)
		food.Transparency = 0
	end)
end
