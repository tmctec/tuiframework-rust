package main

import (
	tea "charm.land/bubbletea/v2"
	"fmt"
	"github.com/tmctec/stickers/v2/flexbox"
	"github.com/tmctec/tuiframework/overlays"
	"github.com/tmctec/tuiframework/page"
	"github.com/tmctec/tuiframework/tabapp"
	"time"
)

type change int

func main() {
	var samples []sample
	for _, mode := range []tabapp.NavBarMode{tabapp.NavBarCompact, tabapp.NavBarExpanded, tabapp.NavBarPath, tabapp.NavBarColumns} {
		for _, pos := range []tabapp.NavBarPosition{tabapp.NavBarTop, tabapp.NavBarLeft} {
			app := tabapp.New()
			app.MustBindKey("x", "Add", change(3))
			conflict := app.AddPage(page.New("Bad").BindKey("x", "", change(1))) != nil
			reserved := app.BindKey("ctrl+c", "", change(2)) != nil
			for _, section := range []string{"Work", "Tools"} {
				s := tabapp.NewSection(section)
				for _, name := range []string{"List", "Edit"} {
					p := page.New(name).BindKey("y", "Edit", change(1)).SetContent(func(g *flexbox.FlexBox, m interface{}, _, _ int) {
						label := fmt.Sprintf("%s %d", name, m.(*tabapp.Model).GetCustomInt("value"))
						g.AddRows([]*flexbox.Row{g.NewRow().AddCells(flexbox.NewCell(1, 1).SetContent(label))})
					})
					s.AddPage(p)
				}
				app.MustAddSection(s)
			}
			app.SetCustomMessageHandler(func(msg tea.Msg) (bool, tea.Cmd) {
				if c, ok := msg.(change); ok {
					app.Model().SetCustom("value", app.Model().GetCustomInt("value")+int(c))
					return true, nil
				}
				return false, nil
			})
			app.SetNavBarMode(mode).SetNavBarPosition(pos).SetNavBarHeight(4).SetNavBarWidth(20)
			w, h := 66, 14
			for _, name := range []string{"initial", "x", "y", "tab", "left", "esc", "modal", "blocked", "reserved", "dismiss", "resize", "tab-again", "timer"} {
				var cmd tea.Cmd
				switch name {
				case "initial", "resize":
					if name == "resize" {
						w, h = 40, 12
					}
					_, cmd = app.Update(tea.WindowSizeMsg{Width: w, Height: h})

				case "timer":
					app.SetNavBarAutoHideTimeout(time.Millisecond)
					_, timer := app.Update(tabapp.NavigateToPathMsg{Path: app.NavPath()})
					_, cmd = app.Update(timer())
				case "modal":
					modal := overlays.NewModal()
					modal.SetTitle("Modal").SetExitKey("esc")
					_, err := app.ShowModal(modal)
					if err != nil {
						panic(err)
					}
				default:
					key := map[string]string{"blocked": "y", "reserved": "ctrl+c", "dismiss": "esc", "tab-again": "tab"}[name]
					if key == "" {
						key = name
					}
					_, cmd = app.Update(tabapp.KeyPress(key))
				}
				state := map[string]any{"path": app.NavPath(), "value": app.Model().GetCustomInt("value"), "command": cmd != nil, "conflict": conflict, "reserved": reserved, "active_page": app.Model().ActivePage, "navigating": app.Model().TabNavActive, "overlays": app.Model().OverlayCount}
				samples = append(samples, capture(fmt.Sprintf("%s/%d/%s", mode.String(), pos, name), w, h, app.View(), state))
			}
		}
	}
	output(samples)
}
