// This probe drives the exported Stickers demos with their normal Bubble Tea messages.
package main

import (
	tea "charm.land/bubbletea/v2"
	"fmt"
	demo10 "github.com/tmctec/stickers/example/demo-10-flex-box-mixed-fixed"
	demo11 "github.com/tmctec/stickers/example/demo-11-flex-box-cell-config"
	demo13 "github.com/tmctec/stickers/example/demo-13-flex-box-mouse"
	demo3 "github.com/tmctec/stickers/example/demo-3-flex-box-with-table"
	demo7 "github.com/tmctec/stickers/example/demo-7-flex-box-simple-borders"
)

func main() {
	var samples []sample
	for _, s := range []struct {
		n     int
		model tea.Model
		w, h  int
		keys  []string
	}{
		{3, demo3.New(), 120, 40, []string{"right", "paste:E", "paste:ddy", "paste:日é", "backspace", "backspace", "backspace", "ctrl+s", "click-header", "click-header", "wheel-down", "wheel-up"}},
		{7, demo7.New(), 70, 23, []string{"b", "b", "b", "b", "b", "b"}},
		{10, demo10.New(), 72, 24, []string{"m"}},
		{11, demo11.New(), 80, 24, []string{"C", "w", "3", "2", "enter", "h", "7", "enter", "w", "4", "enter", "h", "2", "enter", "esc"}},
		{13, demo13.New(), 80, 24, []string{"left", "right", "down", "a", "a", "tiny", "zero"}},
	} {
		m := s.model
		w, h := s.w, s.h
		steps := append([]string{"initial"}, s.keys...)
		for i, key := range steps {
			var msg tea.Msg
			switch key {
			case "initial":
				msg = tea.WindowSizeMsg{Width: w, Height: h}
			case "tiny":
				w, h = 3, 3
				msg = tea.WindowSizeMsg{Width: w, Height: h}
			case "zero":
				w, h = 0, 0
				msg = tea.WindowSizeMsg{Width: w, Height: h}
			case "right":
				msg = tea.KeyPressMsg{Code: tea.KeyRight}
			case "left":
				msg = tea.KeyPressMsg{Code: tea.KeyLeft}
			case "down":
				msg = tea.KeyPressMsg{Code: tea.KeyDown}
			case "enter":
				msg = tea.KeyPressMsg{Code: tea.KeyEnter}
			case "esc":
				msg = tea.KeyPressMsg{Code: tea.KeyEscape}
			case "backspace":
				msg = tea.KeyPressMsg{Code: tea.KeyBackspace}
			case "ctrl+s":
				msg = tea.KeyPressMsg{Code: 's', Mod: tea.ModCtrl}
			case "click-header":
				msg = tea.MouseClickMsg{Button: tea.MouseLeft, X: 47, Y: 13}
			case "wheel-up":
				msg = tea.MouseWheelMsg{Button: tea.MouseWheelUp, X: 48, Y: 15}
			case "wheel-down":
				msg = tea.MouseWheelMsg{Button: tea.MouseWheelDown, X: 48, Y: 15}
			default:
				if len(key) > 6 && key[:6] == "paste:" {
					msg = tea.PasteMsg{Content: key[6:]}
				} else {
					msg = tea.KeyPressMsg{Code: []rune(key)[0], Text: key}
				}
			}
			var cmd tea.Cmd
			m, cmd = m.Update(msg)
			samples = append(samples, capture(fmt.Sprintf("review-%d/%02d-%s", s.n, i, key), w, h, m.View(), map[string]any{"command": cmd != nil, "event": key}))
		}
	}
	output(samples)
}
