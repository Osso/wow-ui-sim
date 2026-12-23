assert(not a:GetChecked() and not b:GetChecked())
a:Click('LeftButton'); tick()
assert(select(4,GetPetActionInfo(1)) and a:GetChecked() and a:GetCheckedTexture():GetAlpha()==1)
b:Click('LeftButton'); tick()
-- Texture alpha is stored as one byte (docs/specs/texture-scalar-alpha.md).
assert(select(4,GetPetActionInfo(2)) and b:GetChecked() and math.abs(b:GetCheckedTexture():GetAlpha()-128/255)<1e-6)
a:Click('LeftButton'); tick()
b:Click('LeftButton'); tick()
assert(not a:GetChecked() and not b:GetChecked())
