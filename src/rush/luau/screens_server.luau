-- Rush Screens (made by RushStudio's screen maker)
-- The server's half: what a button may sell or do is read here, from the
-- button itself, so nobody can buy something for less than its price.
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local StarterGui = game:GetService("StarterGui")

local remote = ReplicatedStorage:FindFirstChild("RushScreens")
if not remote then
	remote = Instance.new("RemoteEvent")
	remote.Name = "RushScreens"
	remote.Parent = ReplicatedStorage
end

local function get(button, name, default)
	local value = button:GetAttribute(name)
	return if type(value) == type(default) then value else default
end

-- Scores that a counter shows exist from the start.
local function scores(player)
	for _, screen in StarterGui:GetChildren() do
		if screen:GetAttribute("RushScreen") then
			for _, item in screen:GetDescendants() do
				if item:GetAttribute("Kind") == "Counter" then
					leaderstat(player, get(item, "Stat", "Coins"), 0)
				end
			end
		end
	end
end
Players.PlayerAdded:Connect(scores)
for _, player in Players:GetPlayers() do
	scores(player)
end

local last = {}
Players.PlayerRemoving:Connect(function(player)
	last[player] = nil
end)

remote.OnServerEvent:Connect(function(player, screenName, buttonName)
	if type(screenName) ~= "string" or type(buttonName) ~= "string" or os.clock() - (last[player] or 0) < 0.25 then
		return
	end
	last[player] = os.clock()
	local screen = StarterGui:FindFirstChild(screenName)
	local root = screen and screen:GetAttribute("RushScreen") and screen:FindFirstChild("Root")
	local button = root and root:FindFirstChild(buttonName)
	local character = player.Character
	local humanoid = character and character:FindFirstChildOfClass("Humanoid")
	local body = character and character:FindFirstChild("HumanoidRootPart")
	if not button or not humanoid or not body or humanoid.Health <= 0 then
		return
	end

	local action = get(button, "Action", "Nothing")
	if action == "Buy" then
		local item, price, stat = get(button, "Gives", "Sword"), math.max(0, math.floor(get(button, "Price", 25))), get(button, "Stat", "Coins")
		local wallet = leaderstat(player, stat, 0)
		if wallet.Value < price then
			remote:FireClient(player, "say", "You need " .. (price - wallet.Value) .. " more " .. stat .. ".")
			playSound("Click", body)
			return
		end
		local ok, why = handOver(player, humanoid, item, get(button, "Strength", 35), true)
		if ok then
			wallet.Value -= price
			playSound("Buy", body)
			remote:FireClient(player, "say", item .. " is yours!")
		else
			remote:FireClient(player, "say", why .. ".")
		end
	elseif action == "Sell for Robux" then
		-- The piece itself knows its number and what it gives.
		local sell = shared.RushSell and shared.RushSell[get(button, "Target", "")]
		if sell then
			sell(player)
		else
			remote:FireClient(player, "say", "This isn't for sale yet.")
		end
	elseif action == "Go to a place" then
		local name = get(button, "Target", "")
		local place = workspace:FindFirstChild(name, true)
		local at = place and (if place:IsA("BasePart") then place.Position + Vector3.new(0, place.Size.Y / 2, 0) elseif place:IsA("Model") then place:GetPivot().Position else nil)
		if at then
			humanoid.Sit = false
			body.AssemblyLinearVelocity = Vector3.zero
			character:PivotTo(CFrame.new(at + Vector3.new(0, 3.5, 0)))
			playSound("Boost", body)
		else
			remote:FireClient(player, "say", 'There is no place called "' .. name .. '".')
		end
	end
end)
