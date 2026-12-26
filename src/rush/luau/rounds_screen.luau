-- What a round says, on every player's screen. "Rounds" puts one of these there.
local TweenService = game:GetService("TweenService")
local screen = script.Parent

local function label(name, props)
	local thing = Instance.new("TextLabel")
	thing.Name = name
	thing.AnchorPoint = Vector2.new(0.5, 0)
	thing.TextColor3 = Color3.new(1, 1, 1)
	for key, value in props do
		thing[key] = value
	end
	thing.Parent = screen
	return thing
end

local line = label("Line", {
	Position = UDim2.new(0.5, 0, 0, 52), Size = UDim2.fromOffset(0, 32), AutomaticSize = Enum.AutomaticSize.X,
	BackgroundColor3 = Color3.fromRGB(20, 22, 28), BackgroundTransparency = 0.2, BorderSizePixel = 0,
	Font = Enum.Font.GothamBold, TextSize = 16, Visible = false,
})
local round = Instance.new("UICorner")
round.CornerRadius = UDim.new(1, 0)
round.Parent = line
local pad = Instance.new("UIPadding")
pad.PaddingLeft, pad.PaddingRight = UDim.new(0, 18), UDim.new(0, 18)
pad.Parent = line

local big = label("Shout", {
	Position = UDim2.new(0.5, 0, 0.26, 0), Size = UDim2.new(0.86, 0, 0, 84), BackgroundTransparency = 1,
	Font = Enum.Font.GothamBlack, TextSize = 38, TextWrapped = true, TextTransparency = 1, TextStrokeTransparency = 1,
})

local function read()
	local words = workspace:GetAttribute("Round")
	line.Visible = type(words) == "string" and words ~= ""
	line.Text = words or ""
end
workspace:GetAttributeChangedSignal("Round"):Connect(read)
read()

local now = 0
workspace:GetAttributeChangedSignal("RoundShout"):Connect(function()
	local words = string.match(workspace:GetAttribute("RoundShout") or "", "^%d+ (.*)$")
	if not words then
		return
	end
	now += 1
	local mine = now
	big.Text = words
	big.Position = UDim2.new(0.5, 0, 0.26, 16)
	big.TextTransparency, big.TextStrokeTransparency = 1, 1
	TweenService:Create(big, TweenInfo.new(0.3, Enum.EasingStyle.Quint, Enum.EasingDirection.Out), { Position = UDim2.new(0.5, 0, 0.26, 0), TextTransparency = 0, TextStrokeTransparency = 0.55 }):Play()
	task.wait(2.4)
	if mine == now then
		TweenService:Create(big, TweenInfo.new(0.4), { TextTransparency = 1, TextStrokeTransparency = 1 }):Play()
	end
end)
