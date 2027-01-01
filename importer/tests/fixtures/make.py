"""Regenerate original 2x2 texture and test geometry. Needs only Python 3."""
import pathlib,struct,zlib,json,base64
d=pathlib.Path(__file__).parent
def chunk(k,v):
 return struct.pack('>I',len(v))+k+v+struct.pack('>I',zlib.crc32(k+v)&0xffffffff)
png=b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>2I5B',2,2,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(bytes([0,255,0,0,255,0,255,0,255,0,0,0,255,255,255,255,255,255])))+chunk(b'IEND',b'')
(d/'assets/checker.png').write_bytes(png)
(d/'tri.obj').write_text('mtllib tri.mtl\no Front\nv 0 0 0\nv 1 0 0\nv 0 1 0\nvt 0 1\nvt 1 1\nvt 0 0\nusemtl Paper\nf 1/1 2/2 3/3\n')
(d/'tri.mtl').write_text('newmtl Paper\nKd 1.0 1.0 1.0\nmap_Kd assets/checker.png\n')
b=struct.pack('<9f6f3H',0,0,0,1,0,0,0,1,0,0,0,1,0,0,1,0,1,2)
(d/'assets/scene.bin').write_bytes(b)
v={'asset':{'version':'2.0'},'scene':0,'scenes':[{'nodes':[0]}],'nodes':[{'translation':[3,4,5],'children':[1]},{'mesh':0,'scale':[-1,2,1],'name':'Mirrored child'}],
   'buffers':[{'byteLength':len(b),'uri':'assets/scene.bin'}],'bufferViews':[{'buffer':0,'byteOffset':0,'byteLength':36},{'buffer':0,'byteOffset':36,'byteLength':24},{'buffer':0,'byteOffset':60,'byteLength':6}],
   'accessors':[{'bufferView':0,'componentType':5126,'count':3,'type':'VEC3','min':[0,0,0],'max':[1,1,0]},{'bufferView':1,'componentType':5126,'count':3,'type':'VEC2'},{'bufferView':2,'componentType':5123,'count':3,'type':'SCALAR'}],
   'images':[{'uri':'assets/checker.png'}],'textures':[{'source':0}],'materials':[{'name':'Paper','pbrMetallicRoughness':{'baseColorTexture':{'index':0},'baseColorFactor':[1,.5,1,1]}}],
   'meshes':[{'primitives':[{'attributes':{'POSITION':0,'TEXCOORD_0':1},'indices':2,'material':0}]}]}
(d/'tri.gltf').write_text(json.dumps(v))
v['images'][0]['uri']='data:image/png;base64,'+base64.b64encode(png).decode()
v['buffers'][0]['uri']='data:application/octet-stream;base64,'+base64.b64encode(b).decode()
(d/'inline.gltf').write_text(json.dumps(v))
del v['buffers'][0]['uri'];b+=b'\0'*(-len(b)%4);v['bufferViews'].append({'buffer':0,'byteOffset':len(b),'byteLength':len(png)});b+=png;v['buffers'][0]['byteLength']=len(b);b+=b'\0'*(-len(b)%4)
v['images']=[{'bufferView':3,'mimeType':'image/png'}]
j=json.dumps(v,separators=(',',':')).encode();j+=b' '*(-len(j)%4)
(d/'tri.glb').write_bytes(struct.pack('<4sII',b'glTF',2,28+len(j)+len(b))+struct.pack('<I4s',len(j),b'JSON')+j+struct.pack('<I4s',len(b),b'BIN\0')+b)
