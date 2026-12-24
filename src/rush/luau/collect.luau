-- Collect & Upgrade (RushStudio template)
-- Fill your backpack with gems, sell them at the gold pad, then buy a bigger
-- backpack, better gloves, and the key to the next zone.

local Players = game:GetService("Players")

local function setting(name, default)
	local v = script:GetAttribute(name)
	return if v == nil then default else v
end
--@sounds

local zones = workspace:WaitForChild("Zones")
local shop = workspace:WaitForChild("Shop")
local state = {}

local function playerFrom(hit)
	local model = hit:FindFirstAncestorOfClass("Model")
	return model and Players:GetPlayerFromCharacter(model)
end

local function show(player)
	local s = state[player]
	player.leaderstats.Cash.Value = s.cash
	player.leaderstats.Bag.Value = s.count .. "/" .. s.size
end

local function join(player)
	local stats = Instance.new("Folder")
	stats.Name = "leaderstats"
	local cash = Instance.new("IntValue")
	cash.Name = "Cash"
	cash.Parent = stats
	local bag = Instance.new("StringValue")
	bag.Name = "Bag"
	bag.Parent = stats
	stats.Parent = player
	state[player] = { cash = 0, count = 0, worth = 0, size = setting("StartBackpack", 10), power = 1, keys = {}, busy = {} }
	show(player)
end
Players.PlayerAdded:Connect(join)
for _, player in Players:GetPlayers() do
	join(player)
end
Players.PlayerRemoving:Connect(function(player)
	state[player] = nil
end)

for _, zone in zones:GetChildren() do
	local value = zone:GetAttribute("GemValue") or 1
	for _, gem in zone:WaitForChild("Gems"):GetChildren() do
		gem.Touched:Connect(function(hit)
			local player = playerFrom(hit)
			local s = player and state[player]
			if not s or gem.Transparency == 1 or s.count >= s.size then
				return
			end
			gem.Transparency = 1
			playSound("Coin", gem)
			s.count += 1
			s.worth += value * s.power
			show(player)
			task.wait(setting("GemRespawn", 7))
			gem.Transparency = 0
		end)
	end
	local gate = zone:FindFirstChild("Gate")
	if gate then
		local cost = zone:GetAttribute("UnlockCost") or 100
		gate.Touched:Connect(function(hit)
			local player = playerFrom(hit)
			local s = player and state[player]
			if not s then
				return
			end
			if not s.keys[zone.Name] and s.cash >= cost then
				s.cash -= cost
				s.keys[zone.Name] = true
				playSound("Win", gate)
				show(player)
			end
			-- The gate opens for a moment for players who own the key.
			if s.keys[zone.Name] and gate.CanCollide then
				gate.CanCollide = false
				gate.Transparency = 0.8
				task.wait(1.5)
				gate.CanCollide = true
				gate.Transparency = 0.35
			end
		end)
	end
end

local function pad(name, action)
	local part = shop:WaitForChild(name)
	part.Touched:Connect(function(hit)
		local player = playerFrom(hit)
		local s = player and state[player]
		if not s or s.busy[name] then
			return
		end
		s.busy[name] = true
		local before = s.cash
		action(s)
		if s.cash ~= before then
			playSound(if s.cash > before then "Coin" else "Buy", part)
		end
		show(player)
		task.wait(0.8)
		s.busy[name] = nil
	end)
end

pad("Sell", function(s)
	s.cash += s.worth
	s.worth = 0
	s.count = 0
end)
pad("Backpack", function(s)
	local cost = setting("BackpackCost", 25)
	if s.cash >= cost then
		s.cash -= cost
		s.size += setting("BackpackStep", 10)
	end
end)
pad("Gloves", function(s)
	local cost = setting("GlovesCost", 60)
	if s.cash >= cost then
		s.cash -= cost
		s.power += 1
	end
end)

while true do
	local dt = task.wait()
	for _, zone in zones:GetChildren() do
		for _, gem in zone.Gems:GetChildren() do
			gem.CFrame *= CFrame.Angles(0, dt * 1.6, 0)
		end
	end
end
