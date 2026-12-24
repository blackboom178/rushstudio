-- Dash: a quick push forward with the Q key, or the Dash button on a phone.
-- Goes into StarterPlayerScripts.
local ContextActionService = game:GetService("ContextActionService")
local Players = game:GetService("Players")
local UserInputService = game:GetService("UserInputService")

local SPEED = 90
local SECONDS = 0.18
local WAIT = 1.2 -- seconds before the next one

local player = Players.LocalPlayer
local ready = true

local function dash(_, state)
	local character = player.Character
	local root = character and character:FindFirstChild("HumanoidRootPart")
	local humanoid = character and character:FindFirstChildOfClass("Humanoid")
	if state ~= Enum.UserInputState.Begin or not ready or not root or not humanoid or humanoid.Health <= 0 then
		return
	end
	ready = false
	local way = if humanoid.MoveDirection.Magnitude > 0.1 then humanoid.MoveDirection.Unit else root.CFrame.LookVector
	local attachment = Instance.new("Attachment")
	attachment.Parent = root
	local push = Instance.new("LinearVelocity")
	push.Attachment0 = attachment
	push.MaxForce = 1e6
	push.VectorVelocity = way * SPEED
	push.Parent = root
	task.wait(SECONDS)
	push:Destroy()
	attachment:Destroy()
	task.wait(WAIT)
	ready = true
end

ContextActionService:BindAction("Dash", dash, false, Enum.KeyCode.Q, Enum.KeyCode.ButtonX)

-- A round button above the jump button, for phones.
if UserInputService.TouchEnabled then
	local gui = Instance.new("ScreenGui")
	gui.Name = "DashButton"
	gui.ResetOnSpawn = false
	gui.Parent = player:WaitForChild("PlayerGui")
	local button = Instance.new("TextButton")
	button.AnchorPoint = Vector2.new(1, 1)
	button.Position = UDim2.new(1, -92, 1, -120)
	button.Size = UDim2.fromOffset(58, 58)
	button.BackgroundColor3 = Color3.fromRGB(20, 22, 28)
	button.BackgroundTransparency = 0.35
	button.TextColor3 = Color3.new(1, 1, 1)
	button.Font = Enum.Font.GothamBold
	button.TextSize = 14
	button.Text = "Dash"
	button.Parent = gui
	local round = Instance.new("UICorner")
	round.CornerRadius = UDim.new(0.5, 0)
	round.Parent = button
	button.Activated:Connect(function()
		dash("Dash", Enum.UserInputState.Begin)
	end)
end
