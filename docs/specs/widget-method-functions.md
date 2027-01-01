# Function objects of widget methods

- [x] Each object type has its own function object for each method: `getmetatable(frame).__index.GetName ~= getmetatable(button).__index.GetName`. INFERRED native: the fill routine of the client allocates a new C closure for each method (clean-room answer 671, VERIFIED for one path), and Wowless expects it for all types (`generated.~cfuncs`).
- [x] All objects of one type share the function objects of the type.
- [x] The copies are made once, when the method table of the type is built.
