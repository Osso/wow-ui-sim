-- Test library with the public interface of CallbackHandler-1.0. The code is written for this
-- test: the licence of Ace3 does not let the repository contain the original.
local lib = LibStub:NewLibrary("CallbackHandler-1.0", 1)
if not lib then return end

local createHandlers = {
	__index = function(events, event)
		local handlers = {}
		rawset(events, event, handlers)
		return handlers
	end,
}

local function call(handler, ...)
	local ok, message = pcall(handler, ...)
	if not ok then geterrorhandler()(message) end
end

function lib:New(target)
	local events = setmetatable({}, createHandlers)

	function target.RegisterCallback(owner, event, handler)
		if type(handler) == "string" then
			local method = handler
			handler = function(...) owner[method](owner, ...) end
		end
		events[event][owner] = handler
	end

	function target.UnregisterCallback(owner, event)
		events[event][owner] = nil
	end

	local callbacks = {}
	function callbacks:Fire(event, ...)
		for _, handler in pairs(events[event]) do call(handler, event, ...) end
	end
	return callbacks
end
