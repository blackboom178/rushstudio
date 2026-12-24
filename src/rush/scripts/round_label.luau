-- Round label: shows what the "Rounds" script says, at the top.
-- Goes into StarterPlayerScripts.
local Players = game:GetService("Players")

local screen = Instance.new("ScreenGui")
screen.Name = "RoundLabel"
screen.ResetOnSpawn = false
local label = Instance.new("TextLabel")
label.AnchorPoint = Vector2.new(0.5, 0)
label.Position = UDim2.new(0.5, 0, 0, 10)
label.Size = UDim2.fromOffset(240, 38)
label.BackgroundColor3 = Color3.fromRGB(20, 22, 28)
label.BackgroundTransparency = 0.2
label.TextColor3 = Color3.new(1, 1, 1)
label.Font = Enum.Font.GothamBold
label.TextSize = 17
local corner = Instance.new("UICorner")
corner.CornerRadius = UDim.new(0, 14)
corner.Parent = label
label.Parent = screen
screen.Parent = Players.LocalPlayer:WaitForChild("PlayerGui")

local function show()
	local words = workspace:GetAttribute("Round")
	label.Text = words or ""
	label.Visible = words ~= nil
end
workspace:GetAttributeChangedSignal("Round"):Connect(show)
show()
