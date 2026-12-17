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

local function point_has_secret(point)
    return hasSecretValue(point.x) or hasSecretValue(point.y)
end

local function curve_has_secret(s)
    for _, point in ipairs(s.points) do
        if point_has_secret(point) then return true end
    end
    return false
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

local fallbackVectorMixin = {}
function fallbackVectorMixin:GetXY() return self.x, self.y end

local function make_vector(x, y)
    if type(CreateVector2D) == 'function' then return CreateVector2D(x, y) end
    return setmetatable({x=x, y=y}, {__index=fallbackVectorMixin})
end

local function copy_point(point, isColor)
    return make_vector(point.x, copy_value(point.y, isColor))
end

local function valid_index(index, count)
    return type(index) == 'number' and index == math.floor(index)
        and index >= 1 and index <= count
end

local baseImpl = {}
function baseImpl:GetType() return state(self).curveType end
function baseImpl:SetType(value) state(self).curveType = value or 0 end
function baseImpl:HasSecretValues() return curve_has_secret(state(self)) end

local sharedBase = {}
for _, name in ipairs({'GetType', 'SetType', 'HasSecretValues'}) do
    sharedBase[name] = luaobject.wrap_method(baseImpl[name], 'LuaCurveObjectBase.' .. name)
end

local function install_query_methods(methods, kind, isColor)
    local function curve(self) return state(self, kind) end
    function methods:ClearPoints() curve(self).points = {} end
    function methods:GetPointCount() return #curve(self).points end
    function methods:GetPoints()
        local points = {}
        for index, point in ipairs(curve(self).points) do
            points[index] = copy_point(point, isColor)
        end
        return points
    end
    function methods:GetPoint(index)
        local point = curve(self).points[index]
        if not point then return nil end
        return copy_point(point, isColor)
    end
end

local function install_add_point(methods, curve, isColor)
    function methods:AddPoint(x, y)
        local s = curve(self)
        if isColor then
            s.points[#s.points + 1] = {x=x or 0, y=copy_value(y or CreateColor(0, 0, 0, 0), true)}
        else
            insert_numeric_point(s.points, x, y)
        end
    end
end

local function install_set_points(methods, curve, isColor)
    function methods:SetPoints(points)
        local replacement = {}
        for index, point in ipairs(points) do
            replacement[index] = {x=point.x, y=copy_value(point.y, isColor)}
        end
        curve(self).points = replacement
    end
end

local function install_remove_point(methods, curve)
    function methods:RemovePoint(index)
        local s = curve(self)
        if not valid_index(index, #s.points) then
            error('Point index out of range', 2)
        end
        table.remove(s.points, index)
    end
end

local function install_defaults(methods, curve)
    function methods:SetToDefaults()
        local s = curve(self)
        s.points = {}
        s.curveType = 0
    end
end

local function install_copy(methods, kind, isColor, create)
    function methods:Copy()
        local s = state(self, kind)
        local result = create()
        local copy = state(result, kind)
        copy.curveType = s.curveType
        for index, point in ipairs(s.points) do
            copy.points[index] = {x=point.x, y=copy_value(point.y, isColor)}
        end
        return result
    end
end

local function install_mutation_methods(methods, kind, isColor, create)
    local function curve(self) return state(self, kind) end
    install_add_point(methods, curve, isColor)
    install_set_points(methods, curve, isColor)
    install_remove_point(methods, curve)
    install_defaults(methods, curve)
    install_copy(methods, kind, isColor, create)
end

local function install_scalar_evaluate(methods, kind)
    function methods:Evaluate(x)
        local s = state(self, kind)
        local input, inputSecret = readCurveInput(x)
        local secret = inputSecret or curve_has_secret(s)
        local value = evaluate_curve(s, input)
        if secret then return wrapCurveOutput(value) end
        return value
    end
end

local function install_color_evaluate(methods, kind)
    function methods:Evaluate(x) return evaluate_curve(state(self, kind), x) end
    function methods:EvaluateUnpacked(x)
        local color = evaluate_curve(state(self, kind), x)
        return color.r, color.g, color.b, color.a
    end
end

local function make_methods(kind, isColor, create)
    local methods = {}
    install_query_methods(methods, kind, isColor)
    install_mutation_methods(methods, kind, isColor, create)
    if isColor then
        install_color_evaluate(methods, kind)
    else
        install_scalar_evaluate(methods, kind)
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
    local methods = make_methods(kind, isColor, create)
    type_obj = luaobject.make_type(kind, methods, sharedBase)
    return create
end

C_CurveUtil = C_CurveUtil or __wow_namespace()
C_CurveUtil.CreateCurve = make_factory('LuaCurveObject', false)
C_CurveUtil.CreateColorCurve = make_factory('LuaColorCurveObject', true)
