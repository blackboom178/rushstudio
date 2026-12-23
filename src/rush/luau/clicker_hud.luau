-- Clicker screen: sends taps and purchases to the server, shows its answers.
local TweenService = game:GetService("TweenService")
local remotes = game:GetService("ReplicatedStorage"):WaitForChild("ClickerRemotes")
local gui = script.Parent
local gems = gui:WaitForChild("Gems")
local rate = gui:WaitForChild("Rate")
local tap = gui:WaitForChild("Tap")
local shop = gui:WaitForChild("Shop")
local full = tap.Size

local function short(n)
	for _, unit in { { 1e9, "B" }, { 1e6, "M" }, { 1e3, "K" } } do
		if n >= unit[1] then
			return string.format("%.1f%s", n / unit[1], unit[2])
		end
	end
	return tostring(math.floor(n))
end

remotes.Update.OnClientEvent:Connect(function(d)
	gems.Text = short(d.gems) .. " gems"
	rate.Text = "+" .. short(d.perClick) .. " per tap, +" .. short(d.perSecond) .. " per second"
	shop.Power.Text = "Stronger taps\n" .. short(d.powerPrice)
	shop.Auto.Text = "Auto miner\n" .. short(d.autoPrice)
	shop.Rebirth.Text = "Rebirth (x" .. (d.rebirths + 2) .. ")\n" .. short(d.rebirthPrice)
	for name, cost in { Power = d.powerPrice, Auto = d.autoPrice, Rebirth = d.rebirthPrice } do
		shop[name].BackgroundTransparency = if d.gems >= cost then 0 else 0.45
	end
end)

tap.Activated:Connect(function()
	remotes.Click:FireServer()
	tap.Size = UDim2.new(full.X.Scale, full.X.Offset * 0.92, full.Y.Scale, full.Y.Offset * 0.92)
	TweenService:Create(tap, TweenInfo.new(0.18, Enum.EasingStyle.Back), { Size = full }):Play()
end)

for _, name in { "Power", "Auto", "Rebirth" } do
	shop:WaitForChild(name).Activated:Connect(function()
		remotes.Buy:FireServer(name)
	end)
end

remotes.Ready:FireServer()
