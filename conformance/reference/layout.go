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

func main() {
	var samples []sample
	style := lipgloss.NewStyle().Border(lipgloss.RoundedBorder()).BorderForeground(lipgloss.Color("#997733")).Padding(0, 1)
	grid := flexbox.New(0, 0)
	side := flexbox.NewCell(1, 1).SetFixedWidth(7).SetStyle(style).SetContent("a界\nlong word")
	body := flexbox.NewCell(1, 1)
	child := flexbox.NewHorizontal(0, 0)
	a := flexbox.NewCell(1, 1).SetContent("柔").SetFixedWidth(3)
	b := flexbox.NewCell(1, 1).SetContent("e\u0301 x").SetFixedHeight(2)
	c := flexbox.NewCell(1, 2).SetContent("Z")
	child.AddColumns([]*flexbox.Column{child.NewColumn().AddCells(a), child.NewColumn().AddCells(b, c)})
	body.SetContentGenerator(func(w, h int) string { child.SetWidth(w).SetHeight(h); return child.Render() })
	grid.AddRows([]*flexbox.Row{grid.NewRow().AddCells(side, body)})
	for _, step := range []struct {
		name string
		w, h int
	}{{"normal", 20, 5}, {"small", 10, 3}, {"grow", 27, 6}} {
		grid.SetWidth(step.w).SetHeight(step.h)
		view := tea.NewView(grid.Render())
		samples = append(samples, capture("nested/"+step.name, step.w, step.h, view, map[string]any{
			"rectangles":         [][]int{rect(side.GetBounds()), rect(body.GetBounds())},
			"content_rectangles": [][]int{rect(side.GetContentBounds()), rect(body.GetContentBounds())},
			"child_rectangles":   [][]int{rect(a.GetBounds()), rect(b.GetBounds()), rect(c.GetBounds())},
		}))
	}

	app := tabapp.New().SetNavBarHeight(0).SetFooterHeight(0).SetHeaderHeight(1)
	app.SetHeader(func(fb *flexbox.FlexBox, _ interface{}) {
		fb.AddRows([]*flexbox.Row{fb.NewRow().AddCells(flexbox.NewCell(1, 1).SetContent("Header"))})
	})
	var left, right *flexbox.Cell
	p := page.New("Summary").SetContent(func(fb *flexbox.FlexBox, _ interface{}, _, _ int) {
		left = flexbox.NewCell(1, 1).SetFixedWidth(5).SetContent("界a").SetStyle(lipgloss.NewStyle().Foreground(lipgloss.Color("#0055aa")))
		right = flexbox.NewCell(2, 1).SetContent("body e\u0301")
		fb.AddRows([]*flexbox.Row{fb.NewRow().AddCells(left, right)})
	})
	app.MustAddPage(p)
	frame := func(name string, w, h int) {
		view := app.View()
		samples = append(samples, capture("page-bands/"+name, w, h, view, map[string]any{
			"rectangles": [][]int{rect(left.GetBounds()), rect(right.GetBounds())},
			"overlays":   app.Model().OverlayCount,
		}))
	}
	app.Update(tea.WindowSizeMsg{Width: 30, Height: 13})
	frame("initial", 30, 13)
	app.Update(tea.WindowSizeMsg{Width: 23, Height: 12})
	frame("resize", 23, 12)
	modal := overlays.NewModal()
	modal.SetExitKey("esc")
	modal.SetTitle("界")
	modal.SetContent(func(fb *flexbox.FlexBox) {
		fb.AddRows([]*flexbox.Row{fb.NewRow().AddCells(flexbox.NewCell(1, 1).SetContent("e\u0301"))})
	})
	if _, err := app.ShowModal(modal); err != nil {
		panic(err)
	}
	frame("modal", 23, 12)
	app.Update(tabapp.KeyPress("esc"))
	frame("dismiss", 23, 12)
	output(samples)
}
