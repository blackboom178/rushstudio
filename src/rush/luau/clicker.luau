-- Clicker (RushStudio template), server side
-- The server owns every number, so nobody can cheat by editing their own copy.
-- Prices grow by Growth each time. Change them in this script's Attributes.

local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local remotes = ReplicatedStorage:WaitForChild("ClickerRemotes")
local crystal = workspace:WaitForChild("Crystal")

local function setting(name, default)
	local v = script:GetAttribute(name)
	return if v == nil then default else v
end
--@sounds

local data = {}

local function price(kind, owned)
	local base = if kind == "Power" then setting("PowerPrice", 25) else setting("AutoPrice", 100)
	return math.floor(base * setting("Growth", 1.35) ^ owned)
end
local function rebirthPrice(d)
	return math.floor(setting("RebirthPrice", 5000) * (d.rebirths + 1) ^ 2)
end

local function send(player)
	local d = data[player]
	if not d then
		return
	end
	player.leaderstats.Gems.Value = d.gems
	player.leaderstats.Rebirths.Value = d.rebirths
	remotes.Update:FireClient(player, {
		gems = d.gems,
		perClick = d.power * (d.rebirths + 1),
		perSecond = d.auto * (d.rebirths + 1),
		powerPrice = price("Power", d.power - 1),
		autoPrice = price("Auto", d.auto),
		rebirthPrice = rebirthPrice(d),
		rebirths = d.rebirths,
	})
end

local function join(player)
	local stats = Instance.new("Folder")
	stats.Name = "leaderstats"
	for _, name in { "Gems", "Rebirths" } do
		local v = Instance.new("IntValue")
		v.Name = name
		v.Parent = stats
	end
	stats.Parent = player
	data[player] = { gems = 0, power = 1, auto = 0, rebirths = 0, last = 0 }
	send(player)
end
Players.PlayerAdded:Connect(join)
for _, player in Players:GetPlayers() do
	join(player)
end
Players.PlayerRemoving:Connect(function(player)
	data[player] = nil
end)

local function click(player)
	local d = data[player]
	-- 20 clicks a second is faster than fingers; more than that is a script.
	if not d or os.clock() - d.last < 0.05 then
		return
	end
	d.last = os.clock()
	if d.last - (d.heard or 0) > 0.12 then
		d.heard = d.last
		playSound("Click", crystal)
	end
	d.gems += d.power * (d.rebirths + 1)
	send(player)
end
remotes.Click.OnServerEvent:Connect(click)

local detector = Instance.new("ClickDetector")
detector.MaxActivationDistance = 60
detector.Parent = crystal
detector.MouseClick:Connect(click)

remotes.Buy.OnServerEvent:Connect(function(player, kind)
	local d = data[player]
	if not d then
		return
	end
	local before = d.gems
	if kind == "Power" and d.gems >= price("Power", d.power - 1) then
		d.gems -= price("Power", d.power - 1)
		d.power += 1
	elseif kind == "Auto" and d.gems >= price("Auto", d.auto) then
		d.gems -= price("Auto", d.auto)
		d.auto += 1
	elseif kind == "Rebirth" and d.gems >= rebirthPrice(d) then
		data[player] = { gems = 0, power = 1, auto = 0, rebirths = d.rebirths + 1, last = 0 }
		playSound("Win", crystal)
	end
	if data[player] == d and d.gems < before then
		playSound("Buy", crystal)
	end
	send(player)
end)

remotes.Ready.OnServerEvent:Connect(send)

task.spawn(function()
	while true do
		local dt = task.wait()
		crystal.CFrame *= CFrame.Angles(0, dt * 0.6, 0)
	end
end)

while true do
	task.wait(1)
	for player, d in data do
		if d.auto > 0 then
			d.gems += d.auto * (d.rebirths + 1)
			send(player)
		end
	end
end
