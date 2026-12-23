-- Parkour moves (runs on each player's own device)
-- Jump again in the air for a double jump. Settings are this script's
-- Attributes: DoubleJumpPower, RunSpeed, WallJump.

local Players = game:GetService("Players")
local UserInputService = game:GetService("UserInputService")

local player = Players.LocalPlayer
local extra = 0
local lastJump = 0

local function setting(name, default)
	local v = script:GetAttribute(name)
	return if v == nil then default else v
end

local function onCharacter(character)
	local humanoid = character:WaitForChild("Humanoid")
	humanoid.WalkSpeed = setting("RunSpeed", 24)
	humanoid.StateChanged:Connect(function(_, new)
		if new == Enum.HumanoidStateType.Landed or new == Enum.HumanoidStateType.Running then
			extra = 1
		end
	end)
	extra = 1
end

player.CharacterAdded:Connect(onCharacter)
if player.Character then
	task.spawn(onCharacter, player.Character)
end

UserInputService.JumpRequest:Connect(function()
	local character = player.Character
	local humanoid = character and character:FindFirstChildOfClass("Humanoid")
	local root = character and character:FindFirstChild("HumanoidRootPart")
	if not humanoid or not root or humanoid.Health <= 0 then
		return
	end
	local now = os.clock()
	if now - lastJump < 0.22 then
		return
	end
	lastJump = now
	if humanoid.FloorMaterial ~= Enum.Material.Air then
		return
	end
	-- Off a wall: push away from it and keep the double jump.
	if setting("WallJump", true) then
		local params = RaycastParams.new()
		params.FilterDescendantsInstances = { character }
		for _, side in { root.CFrame.RightVector, -root.CFrame.RightVector, root.CFrame.LookVector } do
			local wall = workspace:Raycast(root.Position, side * 3, params)
			if wall and wall.Instance.CanCollide then
				root.AssemblyLinearVelocity = wall.Normal * 32 + Vector3.new(0, 54, 0)
				return
			end
		end
	end
	if extra > 0 then
		extra -= 1
		local v = root.AssemblyLinearVelocity
		root.AssemblyLinearVelocity = Vector3.new(v.X, setting("DoubleJumpPower", 58), v.Z)
	end
end)
