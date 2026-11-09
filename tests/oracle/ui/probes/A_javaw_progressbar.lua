-- context: world
-- Rule V3: the timed-action bar: state of player 0's bar for several values; trySetProgressBarValue; hide delay.
P.wait(30)
local bar = UIManager.getProgressBar(0)
P.emit("initial", { exists = tostring(bar ~= nil), value = bar and bar:getValue(), visible = bar and bar:isVisible(), follow = bar and bar:isFollowGameWorld() })
local ok = UIManager.trySetProgressBarValue(0, 0.5)
P.wait(3)
P.emit("value_half", { ok = ok, value = bar:getValue(), visible = bar:isVisible(), x = bar:getX(), y = bar:getY(), w = bar:getWidth(), h = bar:getHeight() })
P.shot("progressbar_half")
UIManager.trySetProgressBarValue(0, 1.0)
local rows = {}
for i = 1, 5 do P.wait(1); rows[#rows + 1] = tostring(bar:isVisible()) end
P.emit("visible_after_value_1_over_5_frames", rows)
UIManager.trySetProgressBarValue(0, 1 / 0)
P.wait(3)
P.emit("value_infinity", { visible = bar:isVisible(), value = bar:getValue() })
P.shot("progressbar_infinity")
UIManager.trySetProgressBarValue(0, 1.0)
P.wait(6)
P.emit("end", { setNonexistentPlayer = tostring(UIManager.trySetProgressBarValue(0, 1.0)), size = getCore():getOptionActionProgressBarSize() })
