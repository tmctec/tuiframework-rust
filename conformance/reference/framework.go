package main

import (
	tea "charm.land/bubbletea/v2"
	"charm.land/lipgloss/v2"
	"github.com/tmctec/stickers/v2/flexbox"
	"github.com/tmctec/tuiframework/overlays"
	"github.com/tmctec/tuiframework/page"
	"github.com/tmctec/tuiframework/tabapp"
	"image"
)

func rect(r image.Rectangle) []int { return []int{r.Min.X, r.Min.Y, r.Max.X, r.Max.Y} }

func cells(fb *flexbox.FlexBox) (*flexbox.Cell, *flexbox.Cell) {
	left := flexbox.NewCell(1, 1).SetFixedWidth(5).SetStyle(lipgloss.NewStyle().Foreground(lipgloss.Color("#0055aa"))).SetContent("界a")
	right := flexbox.NewCell(2, 1).SetContentGenerator(func(w, h int) string { return "body e\u0301" })
	fb.AddRows([]*flexbox.Row{fb.NewRow().AddCells(left, right)})
	return left, right
}

func main() {
	var samples []sample
	box := flexbox.New(0, 0)
	left, right := cells(box)
	for _, step := range []struct {
		name string
		w, h int
	}{{"normal", 18, 3}, {"tiny", 3, 1}, {"zero", 0, 0}, {"resized", 12, 2}, {"mutation", 12, 2}} {
		box.SetWidth(step.w)
		box.SetHeight(step.h)
		if step.name == "mutation" {
			left.SetContent("L").SetFixedWidth(3)
		}
		view := tea.NewView(box.Render())
		samples = append(samples, capture("layout/"+step.name, step.w, step.h, view, map[string]any{
			"rectangles":         [][]int{rect(left.GetBounds()), rect(right.GetBounds())},
			"content_rectangles": [][]int{rect(left.GetContentBounds()), rect(right.GetContentBounds())},
			"hit_left":           box.CellAt(0, 0) == left, "hit_right": box.CellAt(5, 0) == right,
		}))
	}
	app := tabapp.New()
	app.MustAddPage(page.New("One").SetContent(func(fb *flexbox.FlexBox, _ interface{}, _, _ int) { cells(fb) }))
	app.MustAddPage(page.New("Two"))
	w, h := 28, 10
	frame := func(name string, cmd tea.Cmd) {
		m := app.Model()
		state := map[string]any{"active_page": m.ActivePage, "path": app.NavPath(), "navigating": m.TabNavActive, "overlays": m.OverlayCount,
			"mode": m.NavBarMode.String(), "position": int(m.NavBarPosition), "theme": m.Theme.Name(), "command_emitted": cmd != nil,
			"nav_timeout_ns": m.NavBarTimeout.Nanoseconds(), "tab_timeout_ns": m.TabNavTimeout.Nanoseconds(),
			"nav_auto_hide": m.NavBarAutoHide, "focused": m.Focused, "dark_background": m.DarkBackground,
			"header_height": m.HeaderHeight, "footer_height": m.FooterHeight, "nav_height": m.NavBarHeight}
		samples = append(samples, capture("framework/"+name, w, h, app.View(), state))
	}
	_, cmd := app.Update(tea.WindowSizeMsg{Width: w, Height: h})
	frame("initial", cmd)
	for _, key := range []string{"tab", "esc"} {
		_, cmd = app.Update(tabapp.KeyPress(key))
		frame(key, cmd)
	}
	w, h = 19, 8
	_, cmd = app.Update(tea.WindowSizeMsg{Width: w, Height: h})
	frame("resize", cmd)
	modal := overlays.NewModal()
	modal.SetExitKey("esc")
	modal.SetTitle("界")
	modal.SetContent(func(fb *flexbox.FlexBox) { cells(fb) })
	if _, err := app.ShowModal(modal); err != nil {
		panic(err)
	}
	frame("modal", nil)
	_, cmd = app.Update(tabapp.KeyPress("esc"))
	frame("dismiss", cmd)
	chrome := tabapp.New()
	chrome.MustAddPage(page.New("Example").SetContent(func(g *flexbox.FlexBox, _ interface{}, _, _ int) { cells(g) }))
	chrome.SetHeader(func(g *flexbox.FlexBox, _ interface{}) { cells(g) }).SetHeaderHeight(2).SetFooterHeight(2).SetNavBarHeight(2)
	chrome.SetNavBarAutoHide(false)
	chrome.Update(tea.WindowSizeMsg{Width: 36, Height: 16})
	for _, id := range []string{"plain", "borders", "filled", "gradient", "hidden"} {
		switch id {
		case "borders":
			chrome.SetShowNavBarBorder(true).SetShowContentBorder(true).SetHeaderFrame(tabapp.FrameDouble).SetFooterFrame(tabapp.FrameSingle)
		case "filled":
			chrome.SetHeaderFrame(tabapp.FrameFill).SetFooterFrame(tabapp.FrameFill)
		case "gradient":
			chrome.SetBorderBlend(lipgloss.Color("#ffaabb"), lipgloss.Color("#00cc88")).SetContentBackground(lipgloss.Color("#573123"))
		case "hidden":
			chrome.SetFooterHeight(0).SetHeaderHeight(0)
		}
		samples = append(samples, capture("chrome/"+id, 36, 16, chrome.View(), map[string]any{}))
	}
	output(samples)
}
