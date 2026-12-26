package main

import (
	"encoding/json"
	"image"
	"os"

	tea "charm.land/bubbletea/v2"
	uv "github.com/charmbracelet/ultraviolet"
)

type run struct {
	Count  int    `json:"n"`
	Symbol string `json:"s"`
	Width  int    `json:"w"`
	Style  string `json:"sgr,omitempty"`
	URL    string `json:"url,omitempty"`
	Params string `json:"params,omitempty"`
}

type sample struct {
	Case   string         `json:"case"`
	Width  int            `json:"width"`
	Height int            `json:"height"`
	State  map[string]any `json:"state"`
	Frame  [][]run        `json:"frame"`
}

func capture(id string, w, h int, view tea.View, state map[string]any) sample {
	screen := uv.NewScreenBuffer(w, h)
	if w > 0 && h > 0 {
		uv.NewStyledString(view.Content).Draw(screen, image.Rect(0, 0, w, h))
	}
	rows := make([][]run, h)
	for y := 0; y < h; y++ {
		row := []run{}
		for x := 0; x < w; x++ {
			c := screen.CellAt(x, y)
			next := run{Count: 1, Symbol: " ", Width: 1}
			if c != nil {
				next.Symbol, next.Width = c.Content, c.Width
				if !c.Style.IsZero() {
					next.Style = c.Style.String()
				}
				next.URL, next.Params = c.Link.URL, c.Link.Params
			}
			if len(row) > 0 {
				prev := row[len(row)-1]
				prev.Count = 1
				if prev == next {
					row[len(row)-1].Count++
					continue
				}
			}
			row = append(row, next)
		}
		rows[y] = row
	}
	state["title"] = view.WindowTitle
	state["alt_screen"] = view.AltScreen
	state["mouse_mode"] = int(view.MouseMode)
	if view.Cursor != nil {
		state["cursor"] = []int{view.Cursor.X, view.Cursor.Y}
	}
	return sample{id, w, h, state, rows}
}

func output(samples []sample) {
	if err := json.NewEncoder(os.Stdout).Encode(samples); err != nil {
		panic(err)
	}
}
