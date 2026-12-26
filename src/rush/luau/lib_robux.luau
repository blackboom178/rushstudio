
local MarketplaceService = game:GetService("MarketplaceService")
-- True in RushStudio and Roblox Studio, never in the published game.
local TESTING = game:GetService("RunService"):IsStudio()

-- The number, or the address of the page it is on.
local function numberIn(words, page)
	local text = tostring(words)
	return tonumber(string.match(text, page .. "[^/]*/(%d+)") or string.match(text, "^%s*(%d+)%s*$")) or 0
end

-- The sign says what Roblox really asks for, so it is never wrong.
local function showPrice(id, kind, name)
	local sign = part:FindFirstChild("Label")
	local words = sign and sign:FindFirstChild("Text")
	if not words then
		return
	end
	if id == 0 then
		words.Text = name .. "\n" .. (if TESTING then "Free test" else "Soon")
		return
	end
	words.Text = name .. "\nRobux"
	for try = 1, 4 do
		local ok, info = pcall(function()
			return MarketplaceService:GetProductInfo(id, kind)
		end)
		if ok and type(info) == "table" then
			local price = info.PriceInRobux
			words.Text = name .. "\n" .. (if info.IsForSale == false or not price then "Not for sale" else price .. " Robux")
			return
		end
		task.wait(try * 5)
	end
end

-- One way to ask for it at the piece, and one for a button of the screen maker.
local function sellAt(name, action, sell)
	local prompt = Instance.new("ProximityPrompt")
	prompt.ObjectText = name
	prompt.ActionText = action
	prompt.HoldDuration = 0.2
	prompt.MaxActivationDistance = 10
	prompt.RequiresLineOfSight = false
	prompt.Parent = part
	prompt.Triggered:Connect(sell)
	shared.RushSell = shared.RushSell or {}
	shared.RushSell[name] = sell
end

-- "Save progress" hands out what a player had before. Wait for that.
local function progressReady(player)
	local until_ = os.clock() + 45
	while player.Parent and os.clock() < until_ do
		local state = player:GetAttribute("RushProgress")
		if state == "on" or state == "off" then
			return state
		elseif not workspace:GetAttribute("RushSaving") then
			return "none"
		end
		task.wait(0.2)
	end
	return "off"
end
