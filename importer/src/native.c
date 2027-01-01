#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <math.h>
#include <limits.h>
#include "ufbx.h"
#define CGLTF_IMPLEMENTATION
#include "cgltf.h"
#define STBI_NO_STDIO
#define STBI_NO_HDR
#define STBI_NO_PSD
#define STBI_NO_PIC
#define STBI_NO_LINEAR
#define STBI_MAX_DIMENSIONS 16384
#define STB_IMAGE_IMPLEMENTATION
#include "stb_image.h"
typedef struct {float p[3],n[3],uv[2];} Vertex;
typedef struct {void* ctx; char* err;size_t errcap;} Job;
#define MAX_VERTS (12u*1024u*1024u)
#define MAX_IMAGE_BYTES (256u*1024u*1024u)
extern void* br_external(void*,const char*,size_t,size_t*);
extern int br_texture(void*,const char*,const unsigned char*,size_t);
extern int br_material(void*,const char*,const float*,int);
extern int br_mesh(void*,const char*,const Vertex*,size_t,const uint32_t*,size_t,int);
static int fail(Job *j,const char* msg){snprintf(j->err,j->errcap,"%s",msg);return 0;}
unsigned char* br_decode(const unsigned char* bytes,size_t size,int* x,int* y) {
 int comp=0;if(!bytes||size>INT_MAX||!stbi_info_from_memory(bytes,(int)size,x,y,&comp)||*x<=0||*y<=0||(uint64_t)*x * *y*4>MAX_IMAGE_BYTES)return NULL;
 return stbi_load_from_memory(bytes,(int)size,x,y,&comp,4);
}
void br_free(void* p){free(p);}
void* br_alloc(size_t n){return malloc(n?n:1);}
static bool uf_file(void* ctx,ufbx_stream* stream,const char* path,size_t len,const ufbx_open_file_info* info){
 if(info->type!=UFBX_OPEN_FILE_OBJ_MTL)return false;
 size_t n=0;void* data=br_external(ctx,path,len,&n);if(!data)return false;
 bool ok=ufbx_open_memory_ctx(stream,info->context,data,n,NULL,NULL);free(data);return ok;
}
static int read_uf(Job *j,const char* fname,const uint8_t* bytes,size_t size,int obj){
 ufbx_load_opts o={0};o.filename.data=fname;o.filename.length=strlen(fname);
 o.file_format=obj?UFBX_FILE_FORMAT_OBJ:UFBX_FILE_FORMAT_FBX;o.generate_missing_normals=true;o.ignore_animation=true;o.evaluate_skinning=true;o.use_blender_pbr_material=true;
 o.target_axes=ufbx_axes_right_handed_y_up;o.target_unit_meters=1.0;o.obj_unit_meters=1;o.obj_axes=ufbx_axes_right_handed_y_up;
 o.load_external_files=obj;o.ignore_missing_external_files=true;o.obj_search_mtl_by_filename=true;o.open_file_cb.fn=uf_file;o.open_file_cb.user=j->ctx;
 o.node_depth_limit=512;o.temp_allocator.memory_limit=(size_t)768<<20;o.result_allocator.memory_limit=(size_t)768<<20;
 ufbx_error e={0};ufbx_scene* s=ufbx_load_memory(bytes,size,&o,&e);if(!s){ufbx_format_error(j->err,j->errcap,&e);return 0;}
 int ok=1; int* tex=(int*)malloc((s->texture_files.count+1)*sizeof(int)); if(!tex){ok=fail(j,"Out of memory");goto end;}
 for(size_t i=0;i<s->texture_files.count;i++)tex[i]=-2;
 for(size_t i=0;i<s->materials.count;i++){
  ufbx_material* m=s->materials.data[i];ufbx_material_map *map=&m->pbr.base_color, *a=&m->pbr.opacity;
  if(!map->has_value&&!map->texture)map=&m->fbx.diffuse_color;
  float color[4]={0.80f,0.80f,0.80f,1};int id=-1;
  if(map->has_value){for(int k=0;k<3;k++)color[k]=(float)map->value_vec3.v[k];}
  if(a->has_value)color[3]=(float)a->value_real;
  ufbx_texture* t=map->texture;if(!t)t=m->fbx.diffuse_color.texture;
  if(t&&t->file_textures.count)t=t->file_textures.data[0];
  if(t&&t->has_file&&t->file_index<s->texture_files.count){size_t fi=t->file_index;ufbx_texture_file* f=&s->texture_files.data[fi];
   if(tex[fi]==-2)tex[fi]=br_texture(j->ctx,f->relative_filename.length?f->relative_filename.data:f->filename.data,f->content.data,f->content.size);
   id=tex[fi];if(!map->has_value&&id>=0)color[0]=color[1]=color[2]=1;
  }
  if(br_material(j->ctx,m->name.data,color,id)<0){ok=fail(j,"Material limit reached");goto end;}
 }
 for(size_t mi=0;mi<s->nodes.count&&ok;mi++){
  ufbx_node* node=s->nodes.data[mi];ufbx_mesh* m=node->mesh;if(!m||!node->visible||!m->num_triangles)continue;
  if(m->num_triangles>MAX_VERTS/3||m->max_face_triangles>MAX_VERTS/3){ok=fail(j,"Mesh exceeds triangle limit");break;}
  uint32_t* fs=malloc(m->max_face_triangles*3*sizeof(uint32_t));if(!fs){ok=fail(j,"Out of memory");break;}
  ufbx_matrix world=m->skinned_is_local?node->geometry_to_world:ufbx_identity_matrix;ufbx_matrix nmat=ufbx_matrix_for_normals(&world);
  bool flip=ufbx_matrix_determinant(&world)<0.0;
  for(size_t pi=0;pi<m->material_parts.count&&ok;pi++){ufbx_mesh_part* part=&m->material_parts.data[pi];size_t count=part->num_triangles*3;if(!count)continue;
   Vertex* vs=calloc(count,sizeof(*vs));uint32_t* ix=malloc(count*sizeof(*ix));size_t at=0;
   if(!vs||!ix){free(vs);free(ix);ok=fail(j,"Out of memory");break;}
   for(size_t f=0;f<part->num_faces;f++){ufbx_face face=m->faces.data[part->face_indices.data[f]];if(face.num_indices<3)continue;uint32_t n=ufbx_triangulate_face(fs,m->max_face_triangles*3,m,face)*3;
    if(n>count-at){ok=fail(j,"Invalid triangle count");break;}
    for(uint32_t q=0;q<n;q++){uint32_t ix0=fs[flip?(q%3==1?q+1:q%3==2?q-1:q):q];
     ufbx_vec3 p=ufbx_transform_position(&world,ufbx_get_vertex_vec3(&m->skinned_position,ix0)),nn=ufbx_transform_direction(&nmat,ufbx_get_vertex_vec3(&m->skinned_normal,ix0));
     Vertex* v=&vs[at++];for(int k=0;k<3;k++){v->p[k]=(float)p.v[k];v->n[k]=(float)nn.v[k];}
     if(m->vertex_uv.exists){ufbx_vec2 uv=ufbx_get_vertex_vec2(&m->vertex_uv,ix0);v->uv[0]=(float)uv.x;v->uv[1]=1.0f-(float)uv.y;}
    }
   }
   int mat=0;if(part->index<node->materials.count)mat=(int)node->materials.data[part->index]->typed_id+1;
   if(ok&&at){ufbx_vertex_stream stream={vs,at,sizeof(*vs)};size_t vc=ufbx_generate_indices(&stream,1,ix,at,NULL,&e);
    if(!vc||!br_mesh(j->ctx,node->name.data,vs,vc,ix,at,mat))ok=fail(j,"Invalid mesh or scene budget exceeded");}
   free(ix);free(vs);
  }free(fs);
 }
end: free(tex);ufbx_free_scene(s);return ok;
}
#include "gltf.inc"
int br_import(void* ctx,const char* fname,const uint8_t* data,size_t len,int type,char* err,size_t errcap) {
 Job j={ctx,err,errcap};return type<2?read_uf(&j,fname,data,len,type==1):read_gltf(&j,fname,data,len);
}
