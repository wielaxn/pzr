-- context: menu
-- Rules T3, T24: callbacks found through the metatable chain, their argument lists, and call counts over 30 frames.
local LOG = {}
local function log(s) LOG[#LOG + 1] = s end
local C = ISPanel:derive("ProbeCallbacks")
function C:prerender() log("prerender") end
function C:render() log("render") end
function C:update() log("update") end
function C:onResize(w, h) log("onResize:" .. tostring(w) .. "x" .. tostring(h)) end
function C:onScrollPosChanged(xs, ys) log("scroll:" .. tostring(xs) .. "," .. tostring(ys)) end
local p = C:new(100, 100, 200, 100)
p:initialise(); p:instantiate()
p:addToUIManager()
P.wait(3)
LOG = {}
p.javaObject:setWidth(260)   -- marks size changed; onResize at the next update of the element
P.wait(2)
local resizeSeen = {}
for i = 1, #LOG do resizeSeen[#resizeSeen + 1] = LOG[i] end
LOG = {}
p.javaObject:setYScroll(-5); p.javaObject:setYScroll(-5); p.javaObject:setXScroll(-2)
P.wait(1)
local scrollSeen = {}
for i = 1, #LOG do scrollSeen[#scrollSeen + 1] = LOG[i] end
LOG = {}
P.wait(30)
local counts = { prerender = 0, render = 0, update = 0 }
for i = 1, #LOG do if counts[LOG[i]] ~= nil then counts[LOG[i]] = counts[LOG[i]] + 1 end end
P.emit("resize_calls", resizeSeen)
P.emit("scroll_calls", scrollSeen)
P.emit("counts_30_frames", counts)
p:removeFromUIManager()
P.wait(2)
