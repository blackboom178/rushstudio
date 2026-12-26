local gives = setting("Gives", "Coins")
local id = numberIn(setting("ProductId", ""), "product")
local amount = math.max(1, math.floor(setting("Amount", 500)))
local stat = setting("Stat", "Coins")
local NAMES = { Coins = amount .. " " .. stat, ["Skip a stage"] = "Skip a stage", ["Full health"] = "Full health", ["Nothing, it's a tip"] = "Leave a tip" }
local name = setting("ItemName", "")
if name == "" then
	name = NAMES[gives] or gives
end

local function humanoidOf(player)
	return player.Character and player.Character:FindFirstChildOfClass("Humanoid")
end

-- The checkpoint after the one this player has.
local function nextStage(player)
	local now, best, where = player:GetAttribute("RushCheckpoint") or 0, math.huge, nil
	for _, thing in workspace:GetDescendants() do
		if thing:IsA("Script") and thing:GetAttribute("RushBehavior") == "checkpoint" then
			local stage = math.floor(thing:GetAttribute("Stage") or 1)
			if stage > now and stage < best then
				best, where = stage, thing.Parent
			end
		end
	end
	return where, best
end

-- Why this player shouldn't buy it now, or nil.
local function useless(player)
	if gives == "Skip a stage" and not nextStage(player) then
		return "You are at the last stage already."
	end
	local humanoid = humanoidOf(player)
	if gives == "Full health" and humanoid and humanoid.Health >= humanoid.MaxHealth then
		return "You are at full health."
	end
	return nil
end

local function give(player)
	if gives == "Coins" then
		leaderstat(player, stat, 0).Value += amount
		tell(player, "+" .. amount .. " " .. stat .. ". Thank you!")
	elseif gives == "Skip a stage" then
		local where, stage = nextStage(player)
		if where then
			player:SetAttribute("RushCheckpoint", stage)
			leaderstat(player, "Stage", 0).Value = stage
			local humanoid = humanoidOf(player)
			if humanoid and humanoid.Health > 0 then
				player.Character:PivotTo(where.CFrame + Vector3.new(0, where.Size.Y / 2 + 3, 0))
			end
		end
		tell(player, "On to the next stage!")
	elseif gives == "Full health" then
		local humanoid = humanoidOf(player)
		if humanoid and humanoid.Health > 0 then
			humanoid.Health = humanoid.MaxHealth
		end
		tell(player, "You feel great again!")
	else
		tell(player, "Thank you so much!")
	end
	playSound(if gives == "Full health" then "Heal" else "Buy", player.Character and player.Character:FindFirstChild("HumanoidRootPart"))
end

-- Roblox has one place where every purchase of a game arrives. All pieces share
-- it: each one adds what it sells to the list, and the first one answers for all.
local sellers = shared.RushProducts
if not sellers then
	sellers = {}
	shared.RushProducts = sellers
end
if id ~= 0 then
	sellers[id] = { give = give, keep = gives == "Coins" or gives == "Skip a stage" }
end

-- Asks "Save progress" to save now. False when it couldn't.
local function savedNow(player)
	if not workspace:GetAttribute("RushSavesAtOnce") then
		return true -- no "Save progress" in this game, or an older one
	end
	local want = (player:GetAttribute("RushSaveNow") or 0) + 1
	player:SetAttribute("RushSaveNow", want)
	local until_ = os.clock() + 20
	while player.Parent and os.clock() < until_ do
		if (player:GetAttribute("RushSavedAt") or 0) >= want then
			return true
		end
		task.wait(0.1)
	end
	return false
end

-- Roblox asks again until it hears that a player got what they paid for, also
-- days later. The numbers of finished purchases are saved together with the
-- coins, so nobody pays for nothing and nobody gets it twice.
local working = {}
local function onReceipt(receipt)
	local later = Enum.ProductPurchaseDecision.NotProcessedYet
	local player = Players:GetPlayerByUserId(receipt.PlayerId)
	local seller = sellers[receipt.ProductId]
	if not player or not seller or working[receipt.PurchaseId] then
		return later
	end
	working[receipt.PurchaseId] = true
	local ok, decision = pcall(function()
		local state = progressReady(player)
		if seller.keep and state == "off" and not TESTING then
			tell(player, "Your purchase is safe. You'll get it when you join again.")
			return later
		end
		local done = player:GetAttribute("RushBought") or ""
		if not string.find(done, receipt.PurchaseId, 1, true) then
			seller.give(player)
			local list = string.split(done, " ")
			table.insert(list, receipt.PurchaseId)
			while #list > 30 do
				table.remove(list, 1)
			end
			player:SetAttribute("RushBought", table.concat(list, " "))
		end
		if seller.keep and state == "on" and not savedNow(player) then
			return later
		end
		return Enum.ProductPurchaseDecision.PurchaseGranted
	end)
	working[receipt.PurchaseId] = nil
	if not ok then
		warn("Robux Item: " .. tostring(decision))
		return later
	end
	return decision
end
if id ~= 0 and not shared.RushReceipts then
	shared.RushReceipts = true
	MarketplaceService.ProcessReceipt = onReceipt
end

sellAt(name, if id == 0 and TESTING then "Try it" else "Buy", function(player)
	local why = useless(player)
	if why then
		tell(player, why)
	elseif id ~= 0 then
		local ok, problem = pcall(function()
			MarketplaceService:PromptProductPurchase(player, id)
		end)
		if not ok then
			warn("Robux Item: " .. tostring(problem))
			tell(player, "Roblox can't sell this right now.")
		end
	elseif TESTING then
		give(player)
	else
		tell(player, "This isn't for sale yet.")
	end
end)

showPrice(id, Enum.InfoType.Product, name)
