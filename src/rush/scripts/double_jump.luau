-- Double jump: press jump again in the air.
-- Goes into StarterPlayerScripts. Works with the jump button on phones too.
local Players = game:GetService("Players")
local UserInputService = game:GetService("UserInputService")

local JUMPS = 2 -- 3 makes it a triple jump
local POWER = 55

local player = Players.LocalPlayer
local used, last = 0, 0

local function spawned(character)
	local humanoid = character:WaitForChild("Humanoid", 10)
	if not humanoid then
		return
	end
	used = 0
	humanoid.StateChanged:Connect(function(_, new)
		if new == Enum.HumanoidStateType.Landed or new == Enum.HumanoidStateType.Running then
			used = 0
		elseif new == Enum.HumanoidStateType.Jumping then
			used = math.max(used, 1)
			last = os.clock()
		end
	end)
end
player.CharacterAdded:Connect(spawned)
if player.Character then
	task.spawn(spawned, player.Character)
end

UserInputService.JumpRequest:Connect(function()
	local character = player.Character
	local humanoid = character and character:FindFirstChildOfClass("Humanoid")
	local root = character and character:FindFirstChild("HumanoidRootPart")
	if not humanoid or not root or humanoid.FloorMaterial ~= Enum.Material.Air then
		return
	end
	-- Holding the button asks many times a second: one jump for each press.
	if used < JUMPS and os.clock() - last > 0.25 then
		used = math.max(used, 1) + 1
		last = os.clock()
		root.AssemblyLinearVelocity = Vector3.new(root.AssemblyLinearVelocity.X, POWER, root.AssemblyLinearVelocity.Z)
	end
end)
