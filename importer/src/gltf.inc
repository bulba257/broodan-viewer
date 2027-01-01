// cgltf JSON/GLB; all disk I/O is restricted by the Rust asset resolver.
static cgltf_result gl_file(const cgltf_memory_options* m,const cgltf_file_options* f,const char* path,cgltf_size* size,void** data){
 (void)m;size_t n=0;void* p=br_external(f->user_data,path,strlen(path),&n);if(!p)return cgltf_result_file_not_found;
 if(size&&*size>n){free(p);return cgltf_result_data_too_short;}if(size)*size=n;*data=p;return cgltf_result_success;
}
static void gl_release(const cgltf_memory_options* m,const cgltf_file_options* f,void* data){(void)m;(void)f;free(data);}
static const cgltf_texture_view* gl_view(const cgltf_material* m){
 if(!m)return NULL;
 if(m->has_pbr_metallic_roughness)return &m->pbr_metallic_roughness.base_color_texture;
 if(m->has_pbr_specular_glossiness)return &m->pbr_specular_glossiness.diffuse_texture;
 return NULL;
}
static int gl_tex(Job* j,cgltf_image* im){
 const char* name=im->name?im->name:"embedded";
 if(im->buffer_view){const unsigned char* p=cgltf_buffer_view_data(im->buffer_view);
  return p?br_texture(j->ctx,name,p,im->buffer_view->size):-1;}
 if(!im->uri)return -1;
 if(strncmp(im->uri,"data:",5)==0){char* comma=strchr(im->uri,',');if(!comma||comma-im->uri<7||strncmp(comma-7,";base64",7))return -1;
  size_t l=strlen(++comma); if(l<4||l%4)return -1;
  size_t n=l/4*3-(comma[l-1]=='=')-(comma[l-2]=='='); if(n>MAX_IMAGE_BYTES)return -1;
  cgltf_options opt={0};void* p=NULL;if(cgltf_load_buffer_base64(&opt,n,comma,&p)!=cgltf_result_success)return -1;
  int k=br_texture(j->ctx,name,p,n);free(p);return k;}
 char *uri=malloc(strlen(im->uri)+1);if(!uri)return -1;strcpy(uri,im->uri);cgltf_decode_uri(uri);
 int k=br_texture(j->ctx,uri,NULL,0);free(uri);return k;
}
static int gl_prim(Job* j,cgltf_data* s,cgltf_node* node,cgltf_primitive* prim,const ufbx_matrix* world){
 cgltf_primitive_type t=prim->type;
 if(t!=cgltf_primitive_type_triangles&&t!=cgltf_primitive_type_triangle_strip&&t!=cgltf_primitive_type_triangle_fan)return 1;
 if(prim->has_draco_mesh_compression)return fail(j,"Draco-compressed geometry is not supported; export an uncompressed GLB");
 const cgltf_texture_view* tv=gl_view(prim->material);
 int uvset=tv?(tv->has_transform&&tv->transform.has_texcoord?tv->transform.texcoord:tv->texcoord):0;
 const cgltf_accessor *pos=cgltf_find_accessor(prim,cgltf_attribute_type_position,0),*normal=cgltf_find_accessor(prim,cgltf_attribute_type_normal,0),*uv=cgltf_find_accessor(prim,cgltf_attribute_type_texcoord,uvset);
 if(!pos||pos->type!=cgltf_type_vec3||!pos->count||pos->count>MAX_VERTS)return fail(j,"Invalid position accessor");
 size_t nv=pos->count, ni=prim->indices?prim->indices->count:nv;if(ni<3)return 1;if(ni>MAX_VERTS)return fail(j,"glTF exceeds index limit");
 if((normal&&(normal->count!=nv||normal->type!=cgltf_type_vec3))||(uv&&(uv->count!=nv||uv->type!=cgltf_type_vec2)))return fail(j,"Mismatched glTF attributes");
 if(prim->indices&&prim->indices->is_sparse)return fail(j,"Sparse triangle index accessors are not supported");
 size_t nt=t==cgltf_primitive_type_triangles?ni/3:ni-2;
 if(nt>MAX_VERTS/3)return fail(j,"glTF exceeds triangle limit");
 Vertex* vs=calloc(nv,sizeof(*vs));float* temp=malloc(nv*3*sizeof(float));uint32_t* ix=malloc(nt*3*sizeof(*ix));int ok=0;
 if(!vs||!temp||!ix){fail(j,"Out of memory");goto end;}
 if(cgltf_accessor_unpack_floats(pos,temp,nv*3)!=nv*3){fail(j,"Invalid glTF positions");goto end;}
 for(size_t i=0;i<nv;i++){
  ufbx_vec3 p;for(int k=0;k<3;k++)p.v[k]=temp[i*3+k];p=ufbx_transform_position(world,p);
  for(int k=0;k<3;k++)vs[i].p[k]=(float)p.v[k];
 }
 if(normal&&cgltf_accessor_unpack_floats(normal,temp,nv*3)==nv*3){ufbx_matrix m=ufbx_matrix_for_normals(world);
  for(size_t i=0;i<nv;i++){ufbx_vec3 n;for(int k=0;k<3;k++)n.v[k]=temp[i*3+k];n=ufbx_transform_direction(&m,n);for(int k=0;k<3;k++)vs[i].n[k]=(float)n.v[k];}}
 if(uv&&cgltf_accessor_unpack_floats(uv,temp,nv*2)==nv*2){for(size_t i=0;i<nv;i++){
  float u=temp[i*2],v=temp[i*2+1];if(tv&&tv->has_transform){const cgltf_texture_transform* a=&tv->transform;float x=a->scale[0]*u,y=a->scale[1]*v;u=a->offset[0]+x*cosf(a->rotation)-y*sinf(a->rotation);v=a->offset[1]+x*sinf(a->rotation)+y*cosf(a->rotation);}
  vs[i].uv[0]=u;vs[i].uv[1]=v;}}
 int flip=ufbx_matrix_determinant(world)<0;
 for(size_t q=0;q<nt;q++){size_t corners[3];if(t==cgltf_primitive_type_triangles){corners[0]=q*3;corners[1]=q*3+1;corners[2]=q*3+2;}
  else if(t==cgltf_primitive_type_triangle_fan){corners[0]=0;corners[1]=q+1;corners[2]=q+2;}
  else{corners[0]=q+(q%2);corners[1]=q+1-(q%2);corners[2]=q+2;}
  for(int a=0;a<3;a++){size_t c=corners[flip&&a?a==1?2:1:a];size_t idx=prim->indices?cgltf_accessor_read_index(prim->indices,c):c;if(idx>=nv){fail(j,"Invalid glTF index");goto end;}ix[q*3+a]=(uint32_t)idx;}
 }
 if(!normal)for(size_t i=0;i<nt*3;i+=3){const float* p=vs[ix[i]].p;const float* q=vs[ix[i+1]].p;const float* r=vs[ix[i+2]].p;float a[3],b[3],n[3];for(int k=0;k<3;k++){a[k]=q[k]-p[k];b[k]=r[k]-p[k];}
  for(int k=0;k<3;k++)n[k]=a[(k+1)%3]*b[(k+2)%3]-a[(k+2)%3]*b[(k+1)%3];
  for(int c=0;c<3;c++)for(int k=0;k<3;k++)vs[ix[i+c]].n[k]+=n[k];}
 {int mat=prim->material?(int)(prim->material-s->materials)+1:0;
 const char* name=node->name?node->name:node->mesh->name?node->mesh->name:"Mesh";ok=br_mesh(j->ctx,name,vs,nv,ix,nt*3,mat);if(!ok)fail(j,"Invalid mesh or scene budget exceeded");}
end: free(vs);free(ix);free(temp);return ok;
}
static int read_gltf(Job* j,const char* fname,const uint8_t* bytes,size_t size){
 cgltf_options opt={0};opt.file.user_data=j->ctx;opt.file.read=gl_file;opt.file.release=gl_release;cgltf_data* s=NULL;cgltf_result result=cgltf_parse(&opt,bytes,size,&s);
 if(result!=cgltf_result_success)return fail(j,"Invalid glTF/GLB file");
 int ok=0;int* tex=NULL;size_t total=0;
 for(size_t i=0;i<s->buffers_count;i++){if(s->buffers[i].size>((size_t)512<<20)-total){fail(j,"glTF buffers exceed memory budget");goto end;}total+=s->buffers[i].size;}
 if(cgltf_load_buffers(&opt,s,fname)!=cgltf_result_success){fail(j,"Missing or invalid glTF buffer; keep the .bin next to its .gltf");goto end;}
 if(cgltf_validate(s)!=cgltf_result_success){fail(j,"Invalid glTF structure");goto end;}
 for(size_t k=0;k<s->buffer_views_count;k++)if(s->buffer_views[k].has_meshopt_compression){fail(j,"Meshopt-compressed geometry is not supported; export an uncompressed GLB");goto end;}
 tex=malloc((s->images_count+1)*sizeof(int));if(!tex){fail(j,"Out of memory");goto end;}for(size_t i=0;i<s->images_count;i++)tex[i]=-2;
 for(size_t i=0;i<s->materials_count;i++){
  const cgltf_material* m=&s->materials[i];const cgltf_texture_view* tv=gl_view(m);float c[4]={1,1,1,1};
  if(m->has_pbr_metallic_roughness)memcpy(c,m->pbr_metallic_roughness.base_color_factor,sizeof(c));
  else if(m->has_pbr_specular_glossiness)memcpy(c,m->pbr_specular_glossiness.diffuse_factor,sizeof(c));
  if(m->alpha_mode==cgltf_alpha_mode_opaque)c[3]=1;int id=-1;
  if(tv&&tv->texture&&tv->texture->image){size_t ii=(size_t)(tv->texture->image-s->images);if(tex[ii]==-2)tex[ii]=gl_tex(j,&s->images[ii]);id=tex[ii];}
  if(br_material(j->ctx,m->name?m->name:"Material",c,id)<0){fail(j,"Material limit reached");goto end;}
 }
 {const cgltf_scene* chosen=s->scene?s->scene:s->scenes_count?&s->scenes[0]:NULL;
 for(size_t i=0;i<s->nodes_count;i++){cgltf_node* node=&s->nodes[i];if(!node->mesh)continue;
  cgltf_node* root=node;size_t depth=0;while(root->parent){if(++depth>512){fail(j,"glTF node depth limit");goto end;}root=root->parent;}
  if(chosen){int active=0;for(size_t r=0;r<chosen->nodes_count;r++)if(chosen->nodes[r]==root){active=1;break;}if(!active)continue;}
  float m[16];cgltf_node_transform_world(node,m);ufbx_matrix w;for(int c=0;c<4;c++)for(int r=0;r<3;r++)w.cols[c].v[r]=m[c*4+r];
  for(size_t pi=0;pi<node->mesh->primitives_count;pi++)if(!gl_prim(j,s,node,&node->mesh->primitives[pi],&w))goto end;
 }}ok=1;
end:free(tex);cgltf_free(s);return ok;
}
