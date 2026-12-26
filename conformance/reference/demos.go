package main

import (
	tea "charm.land/bubbletea/v2"
	"fmt"
	demo1 "github.com/tmctec/stickers/example/demo-1-flex-box-simple"
	demo10 "github.com/tmctec/stickers/example/demo-10-flex-box-mixed-fixed"
	demo11 "github.com/tmctec/stickers/example/demo-11-flex-box-cell-config"
	demo12 "github.com/tmctec/stickers/example/demo-12-flex-box-row-align"
	demo13 "github.com/tmctec/stickers/example/demo-13-flex-box-mouse"
	demo2 "github.com/tmctec/stickers/example/demo-2-flex-box-horizontal"
	demo3 "github.com/tmctec/stickers/example/demo-3-flex-box-with-table"
	demo6 "github.com/tmctec/stickers/example/demo-6-flex-box-nested-borders"
	demo7 "github.com/tmctec/stickers/example/demo-7-flex-box-simple-borders"
	demo8 "github.com/tmctec/stickers/example/demo-8-flex-box-fixed-rows"
	demo9 "github.com/tmctec/stickers/example/demo-9-flex-box-fixed-width"
)

func main() {
	var samples []sample
	for _, demo := range []struct {
		n int
		m tea.Model
	}{
		{1, demo1.New()},
		{2, demo2.New()},
		{3, demo3.New()},
		{6, demo6.New()},
		{7, demo7.New()},
		{8, demo8.New()},
		{9, demo9.New()},
		{10, demo10.New()},
		{11, demo11.New()},
		{12, demo12.New()},
		{13, demo13.New()},
	} {
		m := demo.m
		w, h := 72, 24
		step := func(name string, msg tea.Msg) {
			var cmd tea.Cmd
			m, cmd = m.Update(msg)
			samples = append(samples, capture(fmt.Sprintf("demo-%d/%s", demo.n, name), w, h, m.View(), map[string]any{"command_emitted": cmd != nil}))
		}
		step("initial", tea.WindowSizeMsg{Width: w, Height: h})
		key := func(s string) { step("key-"+s, tea.KeyPressMsg{Code: []rune(s)[0], Text: s}) }
		switch demo.n {
		case 3:
			step("down", tea.KeyPressMsg{Code: tea.KeyDown})
			step("click-23-10", tea.MouseClickMsg{Button: tea.MouseLeft, X: 23, Y: 10})
			step("wheel-down", tea.MouseWheelMsg{Button: tea.MouseWheelDown, X: 23, Y: 10})
			key("s")
		case 6, 7:
			key("b")
		case 8, 9:
			key("m")
		case 10:
			key("b")
			key("m")
			key("h")
		case 11:
			key("B")
		case 12:
			key("r")
		case 13:
			step("right", tea.KeyPressMsg{Code: tea.KeyRight})
			step("click-65-19", tea.MouseClickMsg{Button: tea.MouseLeft, X: 65, Y: 19})
		}
		w, h = 33, 11
		step("resize", tea.WindowSizeMsg{Width: w, Height: h})
	}
	output(samples)
}
