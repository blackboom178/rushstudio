-- Fades in the title the server sends (a discovered place, a found relic).
local TweenService = game:GetService("TweenService")
local player = game:GetService("Players").LocalPlayer
local title = script.Parent:WaitForChild("Title")
local text = script.Parent:WaitForChild("Text")
local turn = 0

local function fade(to)
	for _, label in { title, text } do
		TweenService:Create(label, TweenInfo.new(0.5), { TextTransparency = to, TextStrokeTransparency = if to == 0 then 0.6 else 1 }):Play()
	end
end

player:GetAttributeChangedSignal("NoticeAt"):Connect(function()
	turn += 1
	local mine = turn
	title.Text = player:GetAttribute("NoticeTitle") or ""
	text.Text = player:GetAttribute("NoticeText") or ""
	fade(0)
	task.wait(2.6)
	if mine == turn then
		fade(1)
	end
end)
