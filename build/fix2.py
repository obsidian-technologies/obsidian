p = r"C:\Users\Notandi\Desktop\obsidian\kernel\src\fs\ramfs.rs"
s = open(p, "rb").read()
# Fix bad byte-char literal b'..' -> b".."
s = s.replace(b"b'..'", b'b".."')
open(p, "wb").write(s)
print("ok")
