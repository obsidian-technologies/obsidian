p = r"C:\Users\Notandi\Desktop\obsidian\kernel\src\fs\ramfs.rs"
s = open(p, "rb").read()
s = s.replace(b'part == b"."', b"part == b'.'")
s = s.replace(b'part == b".."', b"part == b'..'")
open(p, "wb").write(s)
print("ok")
