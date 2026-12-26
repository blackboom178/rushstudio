local CollectionService = game:GetService("CollectionService")

local gives = setting("Gives", "Speed shoes")
local name = setting("PassName", "")
if name == "" then
	name = gives
end
local id = numberIn(setting("PassId", ""), "pass")
local owners = {}

local HAND_OUT = { Sword = "Sword", Hammer = "Hammer", Blaster = "Blaster" }
local BETTER = { ["Speed shoes"] = "Speed", ["Jump boots"] = "Jump", Shield = "Health" }

-- What the pass is good for, each time the player's character appears.
local function equip(player, character)
	local humanoid = character:WaitForChild("Humanoid", 5)
	if not humanoid then
		return
	end
	task.wait(0.3)
	if BETTER[gives] then
		wearBonus(humanoid, BETTER[gives], setting("Strength", 16))
	elseif HAND_OUT[gives] then
		player:WaitForChild("Backpack", 5)
		giveWeapon(player, gives, setting("Strength", 16), RANGE[gives])
	end
end

local function giveScreen(player)
	local gui = player:WaitForChild("PlayerGui", 10)
	if not gui or gui:FindFirstChild("RushDoors") then
		return
	end
	local screen = Instance.new("ScreenGui")
	screen.Name = "RushDoors"
	screen.ResetOnSpawn = false
	local code = script:WaitForChild("Screen"):Clone()
	code.Enabled = true
	code.Parent = screen
	screen.Parent = gui
end

local function give(player)
	if owners[player] then
		return
	end
	owners[player] = true
	if gives == "VIP door" then
		-- The door opens on this player's own screen, for nobody else.
		player:SetAttribute("RushPass" .. part:GetAttribute("RushDoor"), true)
		giveScreen(player)
	elseif gives == "Double coins" then
		task.spawn(function()
			progressReady(player)
			-- Saved together with their progress, so it never doubles twice.
			local mark = "RushMultiplierPass" .. id
			if player.Parent and not player:GetAttribute(mark) then
				player:SetAttribute(mark, true)
				player:SetAttribute("RushMultiplier", (player:GetAttribute("RushMultiplier") or 1) * 2)
			end
		end)
	else
		player.CharacterAdded:Connect(function(character)
			equip(player, character)
		end)
		if player.Character then
			task.spawn(equip, player, player.Character)
		end
	end
end

if gives == "VIP door" then
	part:SetAttribute("RushDoor", if id == 0 then "Test" .. (string.gsub(part.Name, "%W", "")) else tostring(id))
	CollectionService:AddTag(part, "RushDoor")
end

sellAt(name, if id == 0 and TESTING then "Try it" else "Get the pass", function(player)
	if owners[player] then
		tell(player, "You have this already. Thank you!")
	elseif id ~= 0 then
		local ok, why = pcall(function()
			MarketplaceService:PromptGamePassPurchase(player, id)
		end)
		if not ok then
			warn("Game Pass: " .. tostring(why))
			tell(player, "Roblox can't sell this right now.")
		end
	elseif TESTING then
		tell(player, name .. " is yours for this test. On Roblox it costs Robux, once you gave it a number.")
		playSound("Buy")
		give(player)
	else
		tell(player, "This isn't for sale yet.")
	end
end)

MarketplaceService.PromptGamePassPurchaseFinished:Connect(function(player, bought, purchased)
	if purchased and bought == id and id ~= 0 then
		tell(player, name .. " is yours. Thank you!")
		playSound("Buy")
		give(player)
	end
end)

local function joined(player)
	if id == 0 then
		return
	end
	for try = 1, 5 do
		local ok, owns = pcall(function()
			return MarketplaceService:UserOwnsGamePassAsync(player.UserId, id)
		end)
		if ok then
			if owns and player.Parent then
				give(player)
			end
			return
		end
		task.wait(try * 2)
	end
end
Players.PlayerAdded:Connect(joined)
for _, player in Players:GetPlayers() do
	task.spawn(joined, player)
end
Players.PlayerRemoving:Connect(function(player)
	owners[player] = nil
end)

showPrice(id, Enum.InfoType.GamePass, name)
