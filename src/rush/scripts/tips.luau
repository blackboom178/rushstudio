-- Tips: shows a different message at the top every now and then.
-- Goes into StarterPlayerScripts.
local Players = game:GetService("Players")
local TweenService = game:GetService("TweenService")

local EVERY = 30 -- seconds
local TIPS = {
	"Tip: jump right before the edge.",
	"Like the game to help us make more!",
}

local screen = Instance.new("ScreenGui")
screen.Name = "Tips"
screen.ResetOnSpawn = false
local label = Instance.new("TextLabel")
label.AnchorPoint = Vector2.new(0.5, 0)
label.Position = UDim2.new(0.5, 0, 0, -60)
label.AutomaticSize = Enum.AutomaticSize.X
label.Size = UDim2.fromOffset(0, 38)
label.BackgroundColor3 = Color3.fromRGB(20, 22, 28)
label.BackgroundTransparency = 0.15
label.TextColor3 = Color3.new(1, 1, 1)
label.Font = Enum.Font.GothamMedium
label.TextSize = 15
local corner = Instance.new("UICorner")
corner.CornerRadius = UDim.new(1, 0)
corner.Parent = label
local pad = Instance.new("UIPadding")
pad.PaddingLeft = UDim.new(0, 18)
pad.PaddingRight = UDim.new(0, 18)
pad.Parent = label
label.Parent = screen
screen.Parent = Players.LocalPlayer:WaitForChild("PlayerGui")

local slide = TweenInfo.new(0.4, Enum.EasingStyle.Quint)
local n = 0
while true do
	n = n % #TIPS + 1
	label.Text = TIPS[n]
	TweenService:Create(label, slide, { Position = UDim2.new(0.5, 0, 0, 10) }):Play()
	task.wait(6)
	TweenService:Create(label, slide, { Position = UDim2.new(0.5, 0, 0, -60) }):Play()
	task.wait(EVERY)
end
