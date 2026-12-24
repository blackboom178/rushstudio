local kind = setting("Item", "Sword")
local prompt = Instance.new("ProximityPrompt")
prompt.ObjectText = kind
prompt.HoldDuration = 0.2
prompt.MaxActivationDistance = 10
prompt.RequiresLineOfSight = false
prompt.Parent = part

local function offer()
	local price = math.floor(setting("Price", 25))
	prompt.ActionText = if price > 0 then "Buy for " .. price .. " " .. setting("Stat", "Coins") else "Take it"
end
offer()

-- The sign over it, if it has one.
local sign = part:FindFirstChild("Label")
if sign and sign:FindFirstChild("Text") then
	sign.Text.Text = kind .. "\n" .. math.floor(setting("Price", 25)) .. " " .. setting("Stat", "Coins")
end

-- Hands the item over. False: the player has it already.
local function hand(player, humanoid)
	local amount = setting("Strength", 35)
	if WEAPONS[kind] then
		if not giveWeapon(player, kind, amount, RANGE[kind]) then
			return false, "You have it already"
		end
		if setting("Keep", true) then
			keepWeapon(player, kind, amount, RANGE[kind])
		end
	elseif kind == "Health potion" then
		if humanoid.Health >= humanoid.MaxHealth then
			return false, "You are healthy"
		end
		humanoid.Health = math.min(humanoid.Health + amount, humanoid.MaxHealth)
	elseif kind == "Shield" then
		humanoid.MaxHealth += amount
		humanoid.Health = humanoid.MaxHealth
	elseif kind == "Speed shoes" then
		humanoid.WalkSpeed += amount / 5
	else
		humanoid.UseJumpPower = true
		humanoid.JumpPower += amount
	end
	return true
end

local busy = false
prompt.Triggered:Connect(function(player)
	local character = player.Character
	local humanoid = character and character:FindFirstChildOfClass("Humanoid")
	if busy or not humanoid or humanoid.Health <= 0 then
		return
	end
	local price = math.floor(setting("Price", 25))
	local wallet = leaderstat(player, setting("Stat", "Coins"), 0)
	local ok, why = false, "You need " .. (price - wallet.Value) .. " more"
	if wallet.Value >= price then
		ok, why = hand(player, humanoid)
	end
	busy = true
	if ok then
		wallet.Value -= price
		playSound("Buy")
		prompt.ActionText = "Bought!"
	else
		playSound("Click")
		prompt.ActionText = why
	end
	task.wait(1)
	offer()
	busy = false
end)
