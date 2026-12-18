local readCurveInput, wrapCurveOutput, hasSecretValue, isForever = ...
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

local function numeric_value(value, level)
    local plain = readCurveInput(value)
    if type(plain) ~= 'number' then error('curve point requires numeric value', level + 1) end
    return plain
end

local function color_value(value, level)
    local plain = readCurveInput(value)
    if type(plain) ~= 'table' then error('color curve point requires color value', level + 1) end
    return CreateColor(
        numeric_value(plain.r, level), numeric_value(plain.g, level),
        numeric_value(plain.b, level), numeric_value(plain.a, level))
end

local function copy_value(value, isColor)
    if not isColor then return value end
    return CreateColor(value.r, value.g, value.b, value.a)
end

local function quantize_channel(value)
    return (math.floor(value * 255 + 0.5) % 256) / 255
end

local function quantize_color(color)
    return CreateColor(
        quantize_channel(color.r), quantize_channel(color.g),
        quantize_channel(color.b), quantize_channel(color.a))
end

local function interpolate(left, right, fraction, isColor)
    if not isColor then return left + (right - left) * fraction end
    return CreateColor(
        left.r + (right.r - left.r) * fraction,
        left.g + (right.g - left.g) * fraction,
        left.b + (right.b - left.b) * fraction,
        left.a + (right.a - left.a) * fraction)
end

local function evaluate_step(points, target, isColor)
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
            if isColor and target <= left.x then return copy_value(left.y, true) end
            local dx = right.x - left.x
            if dx == 0 then return copy_value(right.y, isColor) end
            return interpolate(left.y, right.y, (target - left.x) / dx, isColor)
        end
    end
    return copy_value(points[#points].y, isColor)
end

local function evaluate_cosine(points, target, isColor)
    for index = 1, #points - 1 do
        local left, right = points[index], points[index + 1]
        if target <= right.x then
            if target <= left.x then return copy_value(left.y, isColor) end
            local dx = right.x - left.x
            if dx == 0 then return copy_value(right.y, isColor) end
            local t = (target - left.x) / dx
            return interpolate(left.y, right.y, (1 - math.cos(math.pi * t)) * 0.5, isColor)
        end
    end
    return copy_value(points[#points].y, isColor)
end

local function catmull_channel(p0, p1, p2, p3, t)
    local t2, t3 = t * t, t * t * t
    return 0.5 * ((2 * p1) + (-p0 + p2) * t
        + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2
        + (-p0 + 3 * p1 - 3 * p2 + p3) * t3)
end

local function catmull_color(a, b, c, d, t)
    return CreateColor(
        catmull_channel(a.r, b.r, c.r, d.r, t),
        catmull_channel(a.g, b.g, c.g, d.g, t),
        catmull_channel(a.b, b.b, c.b, d.b, t),
        catmull_channel(a.a, b.a, c.a, d.a, t))
end

local function evaluate_cubic(points, target)
    if #points < 4 then return evaluate_cosine(points, target, true) end
    local last = #points
    if target <= points[2].x then return copy_value(points[2].y, true) end
    if target >= points[last - 1].x then return copy_value(points[last - 1].y, true) end
    for index = 2, last - 2 do
        local left, right = points[index], points[index + 1]
        if target <= right.x then
            local dx = right.x - left.x
            if dx == 0 then return copy_value(right.y, true) end
            local t = (target - left.x) / dx
            return catmull_color(points[index - 1].y, left.y, right.y, points[index + 2].y, t)
        end
    end
    return copy_value(points[last - 1].y, true)
end

local function evaluate_scalar_curve(s, target)
    local points = s.points
    if #points == 0 then return 0 end
    if #points == 1 then return points[1].y end
    if s.curveType == 1 then return evaluate_step(points, target, false) end
    return evaluate_linear(points, target, false)
end

local function evaluate_color_curve(s, target)
    local points = s.points
    if #points == 0 then return CreateColor(0, 0, 0, 0) end
    if #points == 1 then return evaluate_step(points, target, true) end
    local kind = s.curveType
    local value
    if kind == 1 then value = evaluate_step(points, target, true)
    elseif kind == 2 then value = evaluate_cosine(points, target, true)
    elseif kind == 3 then value = evaluate_cubic(points, target)
    elseif kind == 0 then value = evaluate_linear(points, target, true)
    else error('Color curve interpolation type is not modeled', 2) end
    return value
end

local function point_has_secret(point)
    return hasSecretValue(point.x) or hasSecretValue(point.y)
end

local function accept_secret_input(s, secret, level)
    if not secret then return end
    if isForever and s.secretMarker == 2 then error('secret input rejected', level + 1) end
    s.secretMarker = 1
end

local function points_have_secret(points)
    for _, point in ipairs(points) do
        if point_has_secret(point) then return true end
    end
    return false
end

local function insert_numeric_point(points, x, y)
    local point = {x=x or 0, y=y or 0}
    local low, high = 1, #points + 1
    while low < high do
        local middle = math.floor((low + high) / 2)
        if points[middle].x <= point.x then low = middle + 1 else high = middle end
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

local function convert_index(index, level)
    if type(index) ~= 'number' or index ~= index then
        error('point index must be numeric', level + 1)
    end
    if index < 0 or index > 2147483647 then error('point index out of range', level + 1) end
    return math.floor(index)
end

local baseImpl = {}
function baseImpl:GetType() return state(self).curveType end
function baseImpl:SetType(value) state(self).curveType = value or 0 end
function baseImpl:HasSecretValues() return state(self).secretMarker == 1 end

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
        local position = convert_index(index, 2)
        if position == 0 then return nil end
        local point = curve(self).points[position]
        if not point then return nil end
        return copy_point(point, isColor)
    end
end

local function install_add_point(methods, curve, isColor)
    function methods:AddPoint(x, y)
        local s = curve(self)
        local px = numeric_value(x or 0, 2)
        local secret = hasSecretValue(x) or hasSecretValue(y)
        if isColor then
            local value = color_value(y or CreateColor(0, 0, 0, 0), 2)
            accept_secret_input(s, secret, 2)
            s.points[#s.points + 1] = {x=px, y=value}
        else
            local value = numeric_value(y or 0, 2)
            accept_secret_input(s, secret, 2)
            insert_numeric_point(s.points, px, value)
        end
    end
end

local function build_replacement(points, isColor)
    local count = 0
    for _ in ipairs(points) do count = count + 1 end
    if count > 256 then error('curve point count exceeds 256', 3) end
    local replacement = {}
    for index = 1, count do
        local point = points[index]
        if type(point) ~= 'table' then error('curve point table expected', 3) end
        local x = numeric_value(point.x, 3)
        local y = isColor and color_value(point.y, 3) or numeric_value(point.y, 3)
        replacement[index] = {x=x, y=y}
    end
    if not isColor then table.sort(replacement, function(left, right) return left.x < right.x end) end
    return replacement
end

local function install_set_points(methods, curve, isColor)
    function methods:SetPoints(points)
        local replacement = build_replacement(points, isColor)
        local s = curve(self)
        accept_secret_input(s, points_have_secret(points), 2)
        s.points = replacement
    end
end

local function install_remove_point(methods, curve)
    function methods:RemovePoint(index)
        local s = curve(self)
        local position = convert_index(index, 2)
        if position < 1 or position > #s.points then
            error('Point index out of range', 2)
        end
        table.remove(s.points, position)
    end
end

local function install_defaults(methods, curve)
    function methods:SetToDefaults()
        local s = curve(self)
        s.points = {}
        s.curveType = 0
        if s.secretMarker == 1 then s.secretMarker = 0 end
    end
end

local function install_copy(methods, kind, isColor, create)
    function methods:Copy()
        local s = state(self, kind)
        local result = create()
        local copy = state(result, kind)
        copy.curveType = s.curveType
        copy.secretMarker = s.secretMarker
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
        local secret = inputSecret or s.secretMarker == 1
        local value = evaluate_scalar_curve(s, input)
        if secret then return wrapCurveOutput(value) end
        return value
    end
end

local function install_color_evaluate(methods, kind)
    function methods:Evaluate(x)
        local s = state(self, kind)
        local input, inputSecret = readCurveInput(x)
        local color = evaluate_color_curve(s, input)
        if inputSecret or s.secretMarker == 1 then return wrapCurveOutput(color) end
        return color
    end
    function methods:EvaluateUnpacked(x)
        local s = state(self, kind)
        local input, inputSecret = readCurveInput(x)
        local color = quantize_color(evaluate_color_curve(s, input))
        if inputSecret or s.secretMarker == 1 then
            return wrapCurveOutput(color.r), wrapCurveOutput(color.g),
                wrapCurveOutput(color.b), wrapCurveOutput(color.a)
        end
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
        objects[object] = {kind=kind, isColor=isColor, points={}, curveType=0, secretMarker=0}
        return object
    end
    local methods = make_methods(kind, isColor, create)
    type_obj = luaobject.make_type(kind, methods, sharedBase)
    return create
end

C_CurveUtil = C_CurveUtil or __wow_namespace()
C_CurveUtil.CreateCurve = make_factory('LuaCurveObject', false)
C_CurveUtil.CreateColorCurve = make_factory('LuaColorCurveObject', true)
