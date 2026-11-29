# trofeo-lcd-rs v3.2.0

The themes you share now carry their background picture, and the settings editor is easier to use on small displays.

## Added in 3.2.0

- **Themes carry their background.** *Share your design → Your themes*: **Save my look as a theme** and **Save my look as a theme file to attach** now also copy the still picture you use as `background` (or the one of the theme in use) next to the theme as `<name>.background.jpg`, made smaller (long side at most 1920 px, saved as a JPEG, so it fits what GitHub accepts). `theme = <name>` then also sets the background (a `background` in your own file still wins). **Import a theme file...** takes the picture that sits next to the theme file; **Background picture...** and **No background** on each theme set or remove one. The gallery form has a new *Background picture (optional)* box. Videos and GIFs are not shared, and the picture becomes public with the post, so use one you may show.
- **Settings editor on small displays.** The list of sections on the left now scrolls (before, on a low resolution the lower sections and the *Raw file* page were out of reach) and can be resized; the picture of the screen takes at most about a third of the window and can be hidden with the new *Preview* box in the top bar; the top bar wraps; the window is fitted to the display when it opens; smallest size 640×420.
- Documentation: the *Share your design* part of the options guide, the history and the README. New unit tests for the pictures of the themes (made smaller, only stills, found next to the theme file, the configuration file still wins).

## Notes

- Only a **still picture** (jpg, png, webp, bmp) is shared; a video or a GIF stays out, and the editor says so. The animated *effects* and the solid color, darkening, fit and position are in the theme anyway.
- The picture becomes public with the post: use one you may show.
- Pasting the text of a theme cannot bring a picture: download the theme file and `name.background.jpg` into the same folder and use *Import a theme file...*.
