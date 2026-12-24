-- Camera shake: for explosions and hard hits.
-- Goes into ReplicatedStorage. Use it from a LocalScript:
--   local shake = require(game.ReplicatedStorage.CameraShake)
--   shake(1, 0.4) -- how strong, and for how many seconds
local RunService = game:GetService("RunService")

local strength, left, whole = 0, 0, 1

RunService:BindToRenderStep("CameraShake", Enum.RenderPriority.Camera.Value + 1, function(passed)
	if left <= 0 then
		return
	end
	left -= passed
	local now = strength * math.max(left, 0) / whole
	local t = os.clock() * 28
	local camera = workspace.CurrentCamera
	camera.CFrame *= CFrame.new(math.noise(t, 0) * now, math.noise(0, t) * now, 0) * CFrame.Angles(0, 0, math.noise(t, t) * now * 0.05)
end)

return function(strong: number, seconds: number)
	strength = strong
	left = seconds
	whole = math.max(seconds, 0.01)
end
