from pathlib import Path
import sys
from PIL import Image
src,out=Path(sys.argv[1]),Path(sys.argv[2])
img=Image.open(src).convert("RGBA")
assert img.size==(256,256) and img.getextrema()[3]==(0,255)
out.mkdir(parents=True,exist_ok=True)
for size,name in [(44,"Square44x44Logo"),(150,"Square150x150Logo"),(50,"StoreLogo")]:
    img.resize((size,size),Image.Resampling.LANCZOS).save(out/(name+".png"))
