# Changelog

Notable changes to Broodan Viewer.

## 1.7.0

- Fix the reported missing right and bottom inner frame lines on Windows by rendering the game contour as a filled inward ribbon instead of driver-dependent GL line primitives.
- Preserve matching physical stroke widths in dark/light themes, including clipped edge pixels and rounded lateral joins.
- Keep the established viewer, input, formats, settings and game physics unchanged.

## 1.6.0

- Render the minigame field as a single rounded cutout of the surrounding frame.
- Remove the duplicate interior header divider while retaining the sidebar, original content card and top menu.
- Round wall joins when obstacles reach the left or right frame as well as at the top and bottom. Move game information to a compact overlay.

## 1.5.0

- Integrate the game field with the content frame and match its UI colors.
- Rename visible application, release and game branding to **Broodan**. Preserve legacy settings via fallback loading.

## 1.4.0

- Replace the mini-game's original pillar artwork with flat, subtle, rounded graphite wall protrusions.

## 1.3.0

- Add Broodan Flight, using the loaded model as an actual rendered 3D avatar.
- Increase the density of R-effect particles and use translucent round surface marks.
- Style the application's pop-up menus to match dark and light themes.

## 1.2.0

- Match the bottom and right content insets.
- Add render-only surface marks from small yellow drops; clearing them never alters source geometry or export.

## 1.1.0

- Integrate the window controls, title and application menu in a single native title row.
- Refresh the neutral graphite interface and the temporary particle appearance.

## 1.0.0

- Initial native Rust Windows viewer with FBX/glTF/OBJ loading, GLB/glTF/OBJ conversion, orbit and fly controls, theme preferences, and portable packaging.
