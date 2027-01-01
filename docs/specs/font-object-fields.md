# Private fields of Font objects

- [x] `pairs(font)` gives only slot 0, a userdata without a metatable, and the keys that add-ons set (Wowless `generated.uiobjects.Font.contents`).
- [x] File, height, flags, colors, shadow, justification, spacing, source font and name are read and written only through the methods of the Font.
- [x] An XML Font sets its values through the same methods. An XML Font that inherits keeps each value of the parent that it does not name.
