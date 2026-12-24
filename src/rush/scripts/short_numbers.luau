-- Short numbers: 1250 becomes 1.25K, 3400000 becomes 3.4M.
-- Goes into ReplicatedStorage. Use it anywhere:
--   local short = require(game.ReplicatedStorage.ShortNumbers)
--   label.Text = short(coins.Value)
local ENDS = { "", "K", "M", "B", "T", "Qa", "Qi", "Sx", "Sp", "Oc", "No" }

return function(value: number): string
	local sign = if value < 0 then "-" else ""
	value = math.abs(value)
	if value < 1000 then
		return sign .. tostring(math.floor(value))
	end
	local step = math.min(math.floor(math.log10(value) / 3 + 1e-9), #ENDS - 1)
	-- Cut, not rounded, so nobody seems to have more than they do.
	local cut = math.floor(value / 1000 ^ step * 100 + 1e-6) / 100
	local text = string.gsub(string.gsub(string.format("%.2f", cut), "0+$", ""), "%.$", "")
	return sign .. text .. ENDS[step + 1]
end
