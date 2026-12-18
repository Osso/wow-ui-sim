local readCurveInput, wrapCurveOutput, readCurveNumber, isForever = ...
local luaobject = debug.getregistry().__wow_luaobject
local objects = setmetatable({}, {__mode='k'})
debug.getregistry().__wow_curve_objects = objects
local internalColor = CreateColor

local function state(object, expected)
    local value = objects[object]
    if not value or (expected and value.kind ~= expected) then
        error((expected or 'LuaCurveObject') .. ' expected', 3)
    end
    return value
end

local function stored_value(plain, secret)
    if secret then return wrapCurveOutput(plain) end
    return plain
end

local function result_color(secret, r, g, b, a)
    if secret then return internalColor(r, g, b, a) end
    return CreateColor(r, g, b, a)
end

local function scalar_value(value, level)
    local plain, secret = readCurveInput(value)
    if type(plain) ~= 'number' then error('curve point requires numeric value', level + 1) end
    return stored_value(plain, secret), secret
end

local function color_channel(value, wholeSecret, level)
    local plain, secret = readCurveInput(value)
    if type(plain) ~= 'number' then error('color curve point requires color value', level + 1) end
    local hidden = wholeSecret or secret
    return stored_value(plain, hidden), hidden
end

local function color_value(value, level)
    local plain, wholeSecret = readCurveInput(value)
    if type(plain) ~= 'table' then error('color curve point requires color value', level + 1) end
    local r, sr = color_channel(plain.r, wholeSecret, level)
    local g, sg = color_channel(plain.g, wholeSecret, level)
    local b, sb = color_channel(plain.b, wholeSecret, level)
    local a, sa = color_channel(plain.a, wholeSecret, level)
    return CreateColor(r, g, b, a), wholeSecret or sr or sg or sb or sa
end

local function copy_value(value, isColor)
    if not isColor then return value end
    return CreateColor(value.r, value.g, value.b, value.a)
end

local function stored_number(value)
    return readCurveNumber(value)
end

local function plain_color(value, secret)
    return result_color(secret,
        stored_number(value.r), stored_number(value.g),
        stored_number(value.b), stored_number(value.a))
end

local function plain_point_value(point, isColor, secret)
    if isColor then return plain_color(point.y, secret) end
    return stored_number(point.y)
end

local function quantize_channel(value)
    return (math.floor(readCurveNumber(value) * 255 + 0.5) % 256) / 255
end

local function quantize_channels(color)
    return quantize_channel(color.r), quantize_channel(color.g),
        quantize_channel(color.b), quantize_channel(color.a)
end

local function interpolate(left, right, fraction, isColor, secret)
    if not isColor then return left + (right - left) * fraction end
    return result_color(secret,
        left.r + (right.r - left.r) * fraction,
        left.g + (right.g - left.g) * fraction,
        left.b + (right.b - left.b) * fraction,
        left.a + (right.a - left.a) * fraction)
end

local function step_point(points, target)
    local selected = points[1]
    for index = 2, #points do
        if target < stored_number(points[index].x) then break end
        selected = points[index]
    end
    return selected
end

local function evaluate_step(points, target, isColor)
    local point = step_point(points, target)
    if isColor then return copy_value(point.y, true) end
    return stored_number(point.y)
end

local function evaluate_linear(points, target, isColor, secret)
    for index = 1, #points - 1 do
        local left, right = points[index], points[index + 1]
        local right_x, left_x = stored_number(right.x), stored_number(left.x)
        if target <= right_x then
            if isColor and target <= left_x then return plain_point_value(left, true, secret) end
            local dx = right_x - left_x
            if dx == 0 then return plain_point_value(right, isColor, secret) end
            return interpolate(plain_point_value(left, isColor, secret),
                plain_point_value(right, isColor, secret), (target - left_x) / dx,
                isColor, secret)
        end
    end
    return plain_point_value(points[#points], isColor, secret)
end

local function evaluate_cosine(points, target, isColor, secret)
    for index = 1, #points - 1 do
        local left, right = points[index], points[index + 1]
        local right_x, left_x = stored_number(right.x), stored_number(left.x)
        if target <= right_x then
            if target <= left_x then return plain_point_value(left, isColor, secret) end
            local dx = right_x - left_x
            if dx == 0 then return plain_point_value(right, isColor, secret) end
            local t = (target - left_x) / dx
            return interpolate(plain_point_value(left, isColor, secret),
                plain_point_value(right, isColor, secret),
                (1 - math.cos(math.pi * t)) * 0.5, isColor, secret)
        end
    end
    return plain_point_value(points[#points], isColor, secret)
end

local function catmull_channel(p0, p1, p2, p3, t)
    local t2, t3 = t * t, t * t * t
    return 0.5 * ((2 * p1) + (-p0 + p2) * t
        + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2
        + (-p0 + 3 * p1 - 3 * p2 + p3) * t3)
end

local function catmull_color(a, b, c, d, t, secret)
    return result_color(secret,
        catmull_channel(a.r, b.r, c.r, d.r, t),
        catmull_channel(a.g, b.g, c.g, d.g, t),
        catmull_channel(a.b, b.b, c.b, d.b, t),
        catmull_channel(a.a, b.a, c.a, d.a, t))
end

local function evaluate_cubic(points, target, secret)
    if #points < 4 then return evaluate_cosine(points, target, true, secret) end
    local last = #points
    if target <= stored_number(points[2].x) then
        return plain_point_value(points[2], true, secret)
    end
    if target >= stored_number(points[last - 1].x) then
        return plain_point_value(points[last - 1], true, secret)
    end
    for index = 2, last - 2 do
        local left, right = points[index], points[index + 1]
        local right_x, left_x = stored_number(right.x), stored_number(left.x)
        if target <= right_x then
            local dx = right_x - left_x
            if dx == 0 then return plain_point_value(right, true, secret) end
            local t = (target - left_x) / dx
            return catmull_color(plain_color(points[index - 1].y, secret),
                plain_color(left.y, secret), plain_color(right.y, secret),
                plain_color(points[index + 2].y, secret), t, secret)
        end
    end
    return plain_point_value(points[last - 1], true, secret)
end

local function evaluate_scalar_curve(s, target)
    local points = s.points
    if #points == 0 then return 0 end
    if #points == 1 then return stored_number(points[1].y) end
    if s.curveType == 1 then return evaluate_step(points, target, false) end
    return evaluate_linear(points, target, false)
end

local function evaluate_color_curve(s, target, secret)
    local points = s.points
    if #points == 0 then return result_color(secret, 0, 0, 0, 0) end
    if #points == 1 then return evaluate_step(points, target, true) end
    local kind = s.curveType
    if kind == 1 then return evaluate_step(points, target, true) end
    if kind == 2 then return evaluate_cosine(points, target, true, secret) end
    if kind == 3 then return evaluate_cubic(points, target, secret) end
    if kind == 0 then return evaluate_linear(points, target, true, secret) end
    error('Color curve interpolation type is not modeled', 2)
end

local function accept_secret_input(s, secret, level)
    if not secret then return end
    if isForever and s.secretMarker == 2 then error('secret input rejected', level + 1) end
    s.secretMarker = 1
end

local function insert_numeric_point(points, x, y)
    local point = {x=x, y=y}
    local value = stored_number(x)
    local low, high = 1, #points + 1
    while low < high do
        local middle = math.floor((low + high) / 2)
        if stored_number(points[middle].x) <= value then low = middle + 1 else high = middle end
    end
    table.insert(points, low, point)
end

local fallbackVectorMixin = {}
function fallbackVectorMixin:GetXY() return self.x, self.y end
function fallbackVectorMixin:SetXY(x, y) self.x = x; self.y = y end

local function make_vector(x, y)
    if type(CreateVector2D) == 'function' then return CreateVector2D(x, y) end
    return setmetatable({x=x, y=y}, {__index=fallbackVectorMixin})
end

local function copy_point(point, isColor)
    if isColor then return {x=point.x, y=copy_value(point.y, true)} end
    return make_vector(point.x, point.y)
end

local function truncate_index(value)
    if value >= 0 then return math.floor(value) end
    return math.ceil(value)
end

local function convert_index(index, level)
    if type(index) ~= 'number' or index ~= index then
        error('point index must be numeric', level + 1)
    end
    if index < 0 or index > 2147483647 then error('point index out of range', level + 1) end
    return truncate_index(index - 1) + 1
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
        local px, sx = scalar_value(x or 0, 2)
        local value, sy
        if isColor then
            value, sy = color_value(y or CreateColor(0, 0, 0, 0), 2)
        else
            value, sy = scalar_value(y or 0, 2)
        end
        accept_secret_input(s, sx or sy, 2)
        if isColor then
            s.points[#s.points + 1] = {x=px, y=value}
        else
            insert_numeric_point(s.points, px, value)
        end
    end
end

local function build_replacement(points, isColor)
    local count = 0
    for _ in ipairs(points) do count = count + 1 end
    if not isColor and count > 256 then error('curve point count exceeds 256', 3) end
    local replacement = {}
    local secret = false
    for index = 1, count do
        local point = points[index]
        if type(point) ~= 'table' then error('curve point table expected', 3) end
        local x, sx = scalar_value(point.x, 3)
        local y, sy
        if isColor then y, sy = color_value(point.y, 3) else y, sy = scalar_value(point.y, 3) end
        secret = secret or sx or sy
        replacement[index] = {x=x, y=y}
    end
    if not isColor then
        table.sort(replacement, function(left, right)
            return stored_number(left.x) < stored_number(right.x)
        end)
    end
    return replacement, secret
end

local function install_set_points(methods, curve, isColor)
    function methods:SetPoints(points)
        local replacement, secret = build_replacement(points, isColor)
        local s = curve(self)
        accept_secret_input(s, secret, 2)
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

local function evaluate_color_value(self, kind, x)
    local s = state(self, kind)
    local input, inputSecret = readCurveInput(x)
    local secret = inputSecret or s.secretMarker == 1
    return evaluate_color_curve(s, input, secret), secret
end

local function install_evaluate_unpacked(methods, kind)
    function methods:EvaluateUnpacked(x)
        local color, secret = evaluate_color_value(self, kind, x)
        local r, g, b, a = quantize_channels(color)
        if secret then
            return wrapCurveOutput(r), wrapCurveOutput(g),
                wrapCurveOutput(b), wrapCurveOutput(a)
        end
        return r, g, b, a
    end
end

local function install_color_evaluate(methods, kind)
    function methods:Evaluate(x)
        local color, secret = evaluate_color_value(self, kind, x)
        if secret then return wrapCurveOutput(color) end
        return color
    end
    install_evaluate_unpacked(methods, kind)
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
