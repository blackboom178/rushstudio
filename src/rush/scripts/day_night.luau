-- Day and night: the sun goes round.
-- Goes into ServerScriptService.
local Lighting = game:GetService("Lighting")

local MINUTES = 10 -- real minutes for one whole day

while true do
	local passed = task.wait(0.1)
	Lighting.ClockTime = (Lighting.ClockTime + passed * 24 / (MINUTES * 60)) % 24
end
