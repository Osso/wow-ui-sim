local readCurveInput, wrapCurveOutput, hasSecretValue = ...
local luaobject = debug.getregistry().__wow_luaobject
local objects = setmetatable({}, {__mode='k'})
debug.getregistry().__wow_curve_objects = objects

local function state(object, expected)
    local value = objects[object]
    if not value or (expected and value.kind ~= expected) then
        error((expected or 'LuaCurveObject') .. ' expected', 3)
    end
    return value
end

local function copy_value(value, isColor)
    if not isColor then return value end
    return CreateColor(value.r, value.g, value.b, value.a)
end

local function interpolate(left, right, fraction, isColor)
    if not isColor then return left + (right - left) * fraction end
    return CreateColor(
        left.r + (right.r - left.r) * fraction,
        left.g + (right.g - left.g) * fraction,
        left.b + (right.b - left.b) * fraction,
        left.a + (right.a - left.a) * fraction)
end

-- INFERRED: numeric step curves hold the first point's value below it.
local function evaluate_step(points, target, isColor)
    if isColor and target < points[1].x then error('Color curve lower extrapolation is not modeled', 2) end
    local value = points[1].y
    for index = 2, #points do
        if target < points[index].x then break end
        value = points[index].y
    end
    return copy_value(value, isColor)
end

local function evaluate_linear(points, target, isColor)
    for index = 1, #points - 1 do
        local left, right = points[index], points[index + 1]
        if target <= right.x then
            local dx = right.x - left.x
            if dx == 0 then return copy_value(right.y, isColor) end
            return interpolate(left.y, right.y, (target - left.x) / dx, isColor)
        end
    end
    return copy_value(points[#points].y, isColor)
end

local function evaluate_curve(s, x)
    local points = s.points
    if #points == 0 then
        if s.isColor then return CreateColor(0, 0, 0, 0) end
        return 0
    end
    if #points == 1 then return copy_value(points[1].y, s.isColor) end
    local target = x or 0
    if s.curveType == 1 then
        return evaluate_step(points, target, s.isColor)
    end
    if s.isColor and s.curveType ~= 0 then error('Color curve interpolation type is not modeled', 2) end
    if s.isColor and target < points[1].x then error('Color curve lower extrapolation is not modeled', 2) end
    return evaluate_linear(points, target, s.isColor)
end

local function insert_numeric_point(points, x, y)
    local point = {x=x or 0, y=y or 0}
    local low, high = 1, #points + 1
    while low < high do
        local middle = math.floor((low + high) / 2)
        if points[middle].x <= point.x then
            low = middle + 1
        else
            high = middle
        end
    end
    table.insert(points, low, point)
end

local baseImpl = {}
function baseImpl:GetType() return state(self).curveType end
function baseImpl:SetType(value) state(self).curveType = value or 0 end
function baseImpl:HasSecretValues()
    local s = state(self)
    for _, point in ipairs(s.points) do
        if hasSecretValue(point.x) or hasSecretValue(point.y) then return true end
    end
    return false
end

local sharedBase = {}
for _, name in ipairs({'GetType', 'SetType', 'HasSecretValues'}) do
    sharedBase[name] = luaobject.wrap_method(baseImpl[name], 'LuaCurveObjectBase.' .. name)
end

local function make_methods(isColor, create)
    local methods = {}
    local function point_copy(point)
        return {x=point.x, y=copy_value(point.y, isColor)}
    end
    function methods:AddPoint(x, y)
        local s = state(self)
        if isColor then
            s.points[#s.points + 1] = {x=x or 0, y=copy_value(y or CreateColor(0, 0, 0, 0), true)}
        else
            insert_numeric_point(s.points, x, y)
        end
    end
    function methods:ClearPoints() state(self).points = {} end
    function methods:GetPointCount() return #state(self).points end
    function methods:Copy()
        local s = state(self)
        local result = create()
        local copy = state(result)
        copy.curveType = s.curveType
        for index, point in ipairs(s.points) do
            copy.points[index] = point_copy(point)
        end
        return result
    end
    function methods:Evaluate(x)
        local s = state(self)
        if isColor then return evaluate_curve(s, x) end
        -- Secret inputs evaluate on their payload and yield a secret result.
        local input, secret = readCurveInput(x)
        local value = evaluate_curve(s, input)
        if secret then return wrapCurveOutput(value) end
        return value
    end
    function methods:SetPoints(points)
        local replacement = {}
        for index, point in ipairs(points) do
            replacement[index] = point_copy(point)
        end
        state(self).points = replacement
    end
    function methods:RemovePoint(index)
        -- Best-effort: valid one-based indices compact stored points.
        table.remove(state(self).points, index)
    end
    function methods:GetPoints()
        local points = {}
        for index, point in ipairs(state(self).points) do
            points[index] = point_copy(point)
        end
        return points
    end
    function methods:GetPoint(index)
        local point = state(self).points[index]
        if not point then return nil end
        return point_copy(point)
    end
    function methods:SetToDefaults()
        local s = state(self)
        s.points = {}
        s.curveType = 0
    end
    if isColor then
        function methods:EvaluateUnpacked(x)
            local color = evaluate_curve(state(self), x)
            return color.r, color.g, color.b, color.a
        end
    end
    return methods
end

local function make_factory(kind, isColor)
    local type_obj
    local function create()
        local object = type_obj.new()
        objects[object] = {kind=kind, isColor=isColor, points={}, curveType=0}
        return object
    end
    local methods = make_methods(isColor, create)
    type_obj = luaobject.make_type(kind, methods, sharedBase)
    return create
end

C_CurveUtil = C_CurveUtil or __wow_namespace()
C_CurveUtil.CreateCurve = make_factory('LuaCurveObject', false)
C_CurveUtil.CreateColorCurve = make_factory('LuaColorCurveObject', true)
