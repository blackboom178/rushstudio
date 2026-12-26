
-- A short message at the top of one player's screen.
local function tell(player, words)
	local gui = player:FindFirstChildOfClass("PlayerGui")
	if not gui then
		return
	end
	local old = gui:FindFirstChild("RushNews")
	if old then
		old:Destroy()
	end
	local screen = Instance.new("ScreenGui")
	screen.Name = "RushNews"
	screen.ResetOnSpawn = false
	screen.DisplayOrder = 40
	local label = Instance.new("TextLabel")
	label.AnchorPoint = Vector2.new(0.5, 0)
	label.Position = UDim2.new(0.5, 0, 0, 12)
	label.Size = UDim2.new(0.8, 0, 0, 46)
	label.BackgroundColor3 = Color3.fromRGB(20, 22, 28)
	label.BackgroundTransparency = 0.1
	label.TextColor3 = Color3.new(1, 1, 1)
	label.TextWrapped = true
	label.TextSize = 15
	label.Font = Enum.Font.GothamMedium
	label.Text = words
	local round = Instance.new("UICorner")
	round.CornerRadius = UDim.new(0, 14)
	round.Parent = label
	local most = Instance.new("UISizeConstraint")
	most.MaxSize = Vector2.new(440, 60)
	most.Parent = label
	label.Parent = screen
	screen.Parent = gui
	game:GetService("Debris"):AddItem(screen, 5)
end
