-- Tycoon (RushStudio template)
-- Step on a plot's CLAIM pad to own it. Droppers make ore, the belt carries it
-- to the collector, and the green pad pays you. Coloured pads unlock the next
-- machine: each one has a Cost, what it Unlocks, and what it Requires first.
-- Change prices and values in Properties > Attributes.

local Players = game:GetService("Players")
local ServerStorage = game:GetService("ServerStorage")
local Debris = game:GetService("Debris")

local stock = Instance.new("Folder")
stock.Name = "TycoonStock"
stock.Parent = ServerStorage

local function setting(name, default)
	local v = script:GetAttribute(name)
	return if v == nil then default else v
end
--@sounds
local function playerFrom(hit)
	local model = hit:FindFirstAncestorOfClass("Model")
	return model and Players:GetPlayerFromCharacter(model)
end

local function setLabel(part, text)
	local gui = part:FindFirstChildOfClass("BillboardGui")
	if gui then
		gui.Text.Text = text
	end
end

local function addStats(player)
	local stats = Instance.new("Folder")
	stats.Name = "leaderstats"
	local cash = Instance.new("IntValue")
	cash.Name = "Cash"
	cash.Parent = stats
	stats.Parent = player
end
Players.PlayerAdded:Connect(addStats)
for _, player in Players:GetPlayers() do
	addStats(player)
end

local function runPlot(plot)
	local owner = nil
	local bank = 0
	local bought = {}
	local claim = plot:WaitForChild("Claim")
	local pay = plot:WaitForChild("Collect")
	local pads = plot:WaitForChild("Buttons")
	local items = plot:WaitForChild("Items")

	-- Everything that has to be bought waits in ServerStorage.
	local locked = {}
	for _, item in items:GetChildren() do
		if not item:GetAttribute("Free") then
			locked[item.Name] = item
			item.Parent = stock
		end
	end

	local function startDropper(item)
		local spout = item:FindFirstChild("Spout", true)
		if not spout then
			return
		end
		task.spawn(function()
			while item.Parent == items do
				task.wait(item:GetAttribute("Every") or 1.5)
				if owner then
					local ore = Instance.new("Part")
					ore.Name = "Ore"
					ore.Size = Vector3.new(1.2, 1.2, 1.2)
					ore.Color = item:GetAttribute("OreColor") or Color3.fromRGB(255, 196, 61)
					ore.Material = Enum.Material.SmoothPlastic
					ore.Position = spout.Position - Vector3.new(0, 1.4, 0)
					ore:SetAttribute("Value", item:GetAttribute("Value") or 5)
					ore.Parent = plot
					Debris:AddItem(ore, 25)
				end
			end
		end)
	end

	-- Belt, upgrader and collector work on whatever ore reaches them.
	local belt = items:WaitForChild("Belt")
	belt.AssemblyLinearVelocity = belt.CFrame.LookVector * (belt:GetAttribute("Speed") or 9)

	local function watchUpgrader(item)
		local beam = item:FindFirstChild("Beam", true)
		if beam then
			beam.Touched:Connect(function(ore)
				if ore.Name == "Ore" and not ore:GetAttribute("Upgraded") then
					ore:SetAttribute("Upgraded", true)
					ore:SetAttribute("Value", (ore:GetAttribute("Value") or 1) * (item:GetAttribute("Multiply") or 2))
					ore.Material = Enum.Material.Neon
				end
			end)
		end
	end

	items:WaitForChild("Collector").Touched:Connect(function(ore)
		if ore.Name == "Ore" and ore.Parent then
			bank += ore:GetAttribute("Value") or 0
			ore:Destroy()
			setLabel(pay, "COLLECT\n$" .. bank)
		end
	end)

	local function refreshPads()
		for _, pad in pads:GetChildren() do
			local needs = pad:GetAttribute("Requires")
			local ready = not bought[pad.Name] and owner ~= nil and (needs == nil or needs == "" or bought[needs])
			pad.Transparency = if ready then 0 else 1
			pad.CanTouch = ready and true or false
			local gui = pad:FindFirstChildOfClass("BillboardGui")
			if gui then
				gui.Enabled = ready and true or false
			end
		end
	end

	for _, item in items:GetChildren() do
		startDropper(item)
		watchUpgrader(item)
	end

	for _, pad in pads:GetChildren() do
		pad.Touched:Connect(function(hit)
			local player = playerFrom(hit)
			if player ~= owner or not owner or bought[pad.Name] then
				return
			end
			local cash = player.leaderstats.Cash
			local cost = pad:GetAttribute("Cost") or 0
			if cash.Value < cost then
				return
			end
			cash.Value -= cost
			playSound("Buy", pad)
			bought[pad.Name] = true
			local item = locked[pad:GetAttribute("Unlocks")]
			if item then
				item.Parent = items
				startDropper(item)
				watchUpgrader(item)
			end
			refreshPads()
		end)
	end

	pay.Touched:Connect(function(hit)
		local player = playerFrom(hit)
		if player and player == owner and bank > 0 then
			player.leaderstats.Cash.Value += bank
			playSound("Coin", pay)
			bank = 0
			setLabel(pay, "COLLECT\n$0")
		end
	end)

	claim.Touched:Connect(function(hit)
		local player = playerFrom(hit)
		if player and not owner and not player:GetAttribute("Plot") then
			owner = player
			playSound("Win", claim)
			player:SetAttribute("Plot", plot.Name)
			setLabel(claim, player.DisplayName .. "'s tycoon")
			refreshPads()
		end
	end)

	Players.PlayerRemoving:Connect(function(player)
		if player == owner then
			owner = nil
			setLabel(claim, "CLAIM")
			refreshPads()
		end
	end)

	refreshPads()
end

for _, plot in workspace:WaitForChild("Plots"):GetChildren() do
	task.spawn(runPlot, plot)
end
