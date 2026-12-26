package main

import (
	"encoding/json"
	"fmt"
	"testing"

	tea "charm.land/bubbletea/v2"
	"github.com/tmctec/tuiframework/tabapp"
)

func TestAlbireoShowcase(t *testing.T) {
	app := buildApp()
	app.Update(tea.WindowSizeMsg{Width: 86, Height: 30})
	events := []string{"initial", "2", "right", "a", "3", "c", "4", "a", "b", "c", "f", "esc", "x", "clear", "5", "p", "settings", "down", "right", "r", "esc", "catalog", "down", "right"}
	for _, event := range events {
		switch event {
		case "initial":
		case "catalog":
			if err := app.NavigateToPath([]int{1, 0, 0, 2}); err != nil {
				t.Fatal(err)
			}
		case "clear":
			app.Update(tabapp.ClearAllOverlaysMsg{})
		case "settings":
			press(app, tabapp.KeyPress("s"))
		default:
			press(app, tabapp.KeyPress(event))
		}
		m := app.Model()
		st := getState(m)
		names := map[string]bool{}
		for k := range m.OpenModals {
			names[k] = true
		}
		record := map[string]any{"event": event, "path": app.NavPath(), "title": m.WindowTitle, "theme": m.Theme.Name(),
			"cursor": []int{st.CursorX, st.CursorY}, "fake": st.FakeTabIndex, "position": int(m.NavBarPosition),
			"overlays": m.OverlayCount, "open_modals": names, "row": st.SettingsCursor, "progress": int(m.ProgressState)}
		data, err := json.Marshal(record)
		if err != nil {
			t.Fatal(err)
		}
		fmt.Println("ALBIREO-DEMO " + string(data))
	}
}
