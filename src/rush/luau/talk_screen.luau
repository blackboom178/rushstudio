-- The speech box and the quest list. "Talking Character" puts one of these on
-- each player's screen; the server says what to show.
local Players = game:GetService("Players")
local TweenService = game:GetService("TweenService")
local player = Players.LocalPlayer
local remote = game:GetService("ReplicatedStorage"):WaitForChild("RushTalk")
local screen = script.Parent

local INK, CARD, LINE = Color3.fromRGB(244, 245, 247), Color3.fromRGB(20, 22, 28), Color3.fromRGB(58, 63, 75)
local DIM, BLUE = Color3.fromRGB(170, 176, 188), Color3.fromRGB(42, 107, 255)

local function make(class, parent, props, round)
	local thing = Instance.new(class)
	for name, value in props do
		thing[name] = value
	end
	if round then
		local corner = Instance.new("UICorner")
		corner.CornerRadius = UDim.new(0, round)
		corner.Parent = thing
	end
	thing.Parent = parent
	return thing
end

-- ── The speech box, at the bottom ───────────────────────────────────────────
local box = make("Frame", screen, {
	Name = "Box", AnchorPoint = Vector2.new(0.5, 1), Position = UDim2.new(0.5, 0, 1, -14), Size = UDim2.new(1, -28, 0, 0),
	AutomaticSize = Enum.AutomaticSize.Y, BackgroundColor3 = CARD, BackgroundTransparency = 0.06, BorderSizePixel = 0, Visible = false,
}, 18)
make("UISizeConstraint", box, { MaxSize = Vector2.new(520, 400) })
make("UIPadding", box, { PaddingTop = UDim.new(0, 14), PaddingBottom = UDim.new(0, 14), PaddingLeft = UDim.new(0, 16), PaddingRight = UDim.new(0, 16) })
make("UIListLayout", box, { Padding = UDim.new(0, 8), SortOrder = Enum.SortOrder.LayoutOrder })
make("UIStroke", box, { Color = LINE, Thickness = 1 })
local who = make("TextLabel", box, {
	Name = "Who", LayoutOrder = 1, BackgroundTransparency = 1, Size = UDim2.new(1, 0, 0, 20), Font = Enum.Font.GothamBold, TextSize = 16,
	TextColor3 = INK, TextXAlignment = Enum.TextXAlignment.Left,
})
local words = make("TextLabel", box, {
	Name = "Words", LayoutOrder = 2, BackgroundTransparency = 1, Size = UDim2.new(1, 0, 0, 20), AutomaticSize = Enum.AutomaticSize.Y,
	Font = Enum.Font.Gotham, TextSize = 16, TextColor3 = INK, TextWrapped = true, TextXAlignment = Enum.TextXAlignment.Left,
	TextYAlignment = Enum.TextYAlignment.Top,
})

-- The answers: side by side on a phone held sideways, so the box stays low.
local answers = make("Frame", box, {
	Name = "Answers", LayoutOrder = 3, BackgroundTransparency = 1, Size = UDim2.new(1, 0, 0, 0), AutomaticSize = Enum.AutomaticSize.Y,
})
local flow = make("UIListLayout", answers, { Padding = UDim.new(0, 8), SortOrder = Enum.SortOrder.LayoutOrder })
local function sideBySide(choices)
	local camera = workspace.CurrentCamera
	if not camera or camera.ViewportSize.Y > 560 or camera.ViewportSize.X < 560 then
		return false
	end
	for _, choice in choices do
		if (utf8.len(choice) or #choice) > 72 / #choices then
			return false
		end
	end
	return true
end

local character, turn = nil, 0
local buttons = {}

local function close()
	turn += 1
	character = nil
	box.Visible = false
end

local function say(from, name, text, choices)
	turn += 1
	local mine = turn
	character = from
	who.Text = name
	for _, button in buttons do
		button:Destroy()
	end
	buttons = {}
	local row = sideBySide(choices)
	flow.FillDirection = if row then Enum.FillDirection.Horizontal else Enum.FillDirection.Vertical
	for i, choice in choices do
		local button = make("TextButton", answers, {
			Name = "Choice" .. i, LayoutOrder = 10 + i,
			Size = if row then UDim2.new(1 / #choices, -8 * (#choices - 1) / #choices, 0, 44) else UDim2.new(1, 0, 0, 40), BackgroundColor3 = if i == 1 then BLUE else LINE,
			BorderSizePixel = 0, AutoButtonColor = true, Font = Enum.Font.GothamMedium, TextSize = 15, TextColor3 = INK, Text = choice, TextWrapped = true,
		}, 12)
		button.Activated:Connect(function()
			if turn == mine then
				remote:FireServer(from, i)
				if i == #choices then
					close()
				end
			end
		end)
		table.insert(buttons, button)
	end
	box.Visible = true
	-- The words come out one after another. The box has its full size at once.
	words.Text = text
	local letters = utf8.len(text) or #text
	for shown = 0, letters, 2 do
		if turn ~= mine then
			return
		end
		words.MaxVisibleGraphemes = shown
		task.wait()
	end
	words.MaxVisibleGraphemes = -1
	-- Walked away.
	while turn == mine do
		local body = player.Character and player.Character:FindFirstChild("HumanoidRootPart")
		if not from.Parent or not body or (body.Position - from.Position).Magnitude > 22 then
			close()
			return
		end
		task.wait(0.3)
	end
end

remote.OnClientEvent:Connect(say)

-- ── Quests, at the top left ─────────────────────────────────────────────────
local list = make("TextLabel", screen, {
	Name = "Quests", Position = UDim2.fromOffset(14, 64), Size = UDim2.fromOffset(0, 0), AutomaticSize = Enum.AutomaticSize.XY,
	BackgroundColor3 = CARD, BackgroundTransparency = 0.25, BorderSizePixel = 0, Font = Enum.Font.GothamMedium, TextSize = 14,
	TextColor3 = INK, TextXAlignment = Enum.TextXAlignment.Left, Visible = false,
}, 12)
make("UIPadding", list, { PaddingTop = UDim.new(0, 8), PaddingBottom = UDim.new(0, 8), PaddingLeft = UDim.new(0, 12), PaddingRight = UDim.new(0, 12) })

local function refresh()
	local lines = {}
	for name, text in player:GetAttributes() do
		if string.sub(name, 1, 9) == "QuestLine" and type(text) == "string" and text ~= "" then
			table.insert(lines, text)
		end
	end
	table.sort(lines)
	list.Text = table.concat(lines, "\n")
	list.Visible = #lines > 0
end
player.AttributeChanged:Connect(function(name)
	if string.sub(name, 1, 9) == "QuestLine" then
		refresh()
	end
end)
refresh()
