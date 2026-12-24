-- Slide: moves a part to another spot and back, smoothly.
-- Goes inside a part. It's for doors, walls and traps. To carry players, use
-- the "Moving Platform" behavior instead.
local TweenService = game:GetService("TweenService")

local part = script.Parent
local BY = Vector3.new(0, 8, 0) -- how far, in studs
local SECONDS = 2 -- one way
local REST = 1 -- seconds at each end

part.Anchored = true
local from = part.CFrame
local info = TweenInfo.new(SECONDS, Enum.EasingStyle.Quad, Enum.EasingDirection.InOut)
while part.Parent do
	for _, goal in { from + BY, from } do
		local tween = TweenService:Create(part, info, { CFrame = goal })
		tween:Play()
		tween.Completed:Wait()
		task.wait(REST)
	end
end
