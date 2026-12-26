pub const NAMES: [&str; 16] = [
    "Theme",
    "Nav bar position",
    "Nav bar order",
    "Nav bar mode",
    "Nav bar autohide",
    "Autohide timeout",
    "Tab-nav timeout",
    "Header height",
    "Header border",
    "Nav bar border",
    "Content border",
    "Footer height",
    "Footer border",
    "Key glow",
    "Terminal colors",
    "Follow terminal",
];
pub const HELP: [&str; 16] = ["Colors for every page, tab and overlay. Cyberpunk is the custom one.","Top draws the nav bar across the top; Left draws it as a sidebar.","A top nav bar sits below or above the header. A sidebar ignores this.","Compact: one strip with crumbs. Expanded: a row per level. Path: the route with a drop-down. Columns: one per level.","Hide the nav bar after the timeout. Tab or Shift+Tab brings it back.","Seconds before the nav bar hides again, from 1 to 30.","Seconds the arrows keep steering tabs after Tab, from 0.5 to 10.","Lines of header content, from 0 (hidden) to 5. A border adds a row above and below.","None, a single or double line around the header, or a solid fill with reversed text.","Border around the nav bar, across the top or down the side.","Border around the page content.","Lines of footer content, from 0 (hidden) to 5. A border adds a row above and below.","None, a single or double line around the footer, or a solid fill with reversed keys.","Pressed keys briefly light up in the footer.","The terminal's own background and text color take the theme's, so the edge around the screen matches.","Switch between the light and the dark theme of a family as the terminal's background says."];
