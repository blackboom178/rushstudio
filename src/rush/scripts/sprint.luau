-- Sprint: hold Shift, or the Run button on a phone, to go faster.
-- Goes into StarterPlayerScripts.
local ContextActionService = game:GetService("ContextActionService")
local Players = game:GetService("Players")
local UserInputService = game:GetService("UserInputService")

local FASTER = 1.6 -- times the usual speed

local player = Players.LocalPlayer
local usual -- the speed before sprinting

local function sprint(_, state)
	local humanoid = player.Character and player.Character:FindFirstChildOfClass("Humanoid")
	if not humanoid then
		return
	end
	if state == Enum.UserInputState.Begin and not usual then
		usual = humanoid.WalkSpeed
		humanoid.WalkSpeed = usual * FASTER
	elseif state ~= Enum.UserInputState.Begin and usual then
		humanoid.WalkSpeed = usual
		usual = nil
	end
end
player.CharacterAdded:Connect(function()
	usual = nil
end)

ContextActionService:BindAction("Sprint", sprint, false, Enum.KeyCode.LeftShift, Enum.KeyCode.ButtonL3)

-- A round button above the jump button, for phones.
if UserInputService.TouchEnabled then
	local gui = Instance.new("ScreenGui")
	gui.Name = "SprintButton"
	gui.ResetOnSpawn = false
	gui.Parent = player:WaitForChild("PlayerGui")
	local button = Instance.new("TextButton")
	button.AnchorPoint = Vector2.new(1, 1)
	button.Position = UDim2.new(1, -24, 1, -120)
	button.Size = UDim2.fromOffset(58, 58)
	button.BackgroundColor3 = Color3.fromRGB(20, 22, 28)
	button.BackgroundTransparency = 0.35
	button.TextColor3 = Color3.new(1, 1, 1)
	button.Font = Enum.Font.GothamBold
	button.TextSize = 14
	button.Text = "Run"
	button.Parent = gui
	local round = Instance.new("UICorner")
	round.CornerRadius = UDim.new(0.5, 0)
	round.Parent = button
	button.InputBegan:Connect(function(input)
		if input.UserInputType == Enum.UserInputType.Touch then
			sprint("Sprint", Enum.UserInputState.Begin)
			input.Changed:Connect(function()
				if input.UserInputState == Enum.UserInputState.End or input.UserInputState == Enum.UserInputState.Cancel then
					sprint("Sprint", Enum.UserInputState.End)
				end
			end)
		end
	end)
end
