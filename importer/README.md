# brudan_import
A synchronous offline surface-mesh reader. build.rs links vendored ufbx 0.21.1, cgltf 1.15 and stb_image 2.30 into the portable viewer. C source/header licenses are in vendor/LICENSE-*; no installed model editor, importer DLL, or cloud service is used.

* FBX: binary or text, hierarchy/instances and pivot transforms, static evaluated skinned geometry, per-instance materials, embedded and external diffuse textures.
* OBJ: polygons triangulated, object/group/material splits, UVs, normals, relative .mtl and diffuse textures.
* GLB/glTF: default scene, nested nodes, mirrored transforms and winding, indexed/nonindexed triangles, strips and fans, sparse vertex attributes, base color, selected material UV set with KHR_texture_transform, bufferView, data URI and local files.
* Output: coordinates in right-handed Y-up; FBX units converted to metres; raw decoded color textures are RGBA8 with top-left origin. All material indices are valid. Source files are never modified. PBR roughness/metalness/normal maps, animation, morph playback and glTF skin evaluation are not part of this static base-color viewer. Compressed Draco/meshopt and KTX2 images are not supported.
* Safety: size budgets for source, buffers, textures, geometry; sidecars limited to the model folder and descendants; URIs never fetched from the Internet. Missing/unsupported base-color images fall back to material color. Unsupported geometry formats and bad files return errors.

Regressions: cargo test --release. For private/local compatibility checks: cargo run --release --example inspect -- <model paths...>. Tests contain original minimal geometry, not user models.
