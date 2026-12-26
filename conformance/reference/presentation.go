package main

import (
	"strings"

	tea "charm.land/bubbletea/v2"
	"charm.land/lipgloss/v2"
	"github.com/tmctec/tuiframework/overlays"
	"github.com/tmctec/tuiframework/styles"
)

func main() {
	var samples []sample
	bg := lipgloss.Color("#13191f")
	modal := overlays.NewModal().SetTitle("確認").SetExitKey("esc")
	modal.Overlay.SetContent("e\u0301 body")
	modal.SetWidthPct(50).SetHeightPct(60)
	note := overlays.Warning("界").SetPosition(overlays.PositionTopRight).SetWidth(17)
	for _, size := range [][2]int{{34, 12}, {24, 9}} {
		w, h := size[0], size[1]
		canvas := overlays.NewCanvas().Reset(w, h, bg)
		lines := make([]string, h)
		for i := range lines {
			lines[i] = lipgloss.NewStyle().Foreground(lipgloss.Color("#82aaff")).Render(strings.Repeat("界", w/2))
		}
		canvas.Draw(lines, 0, 0, w, h, bg)
		for _, item := range []struct {
			name string
			o    *overlays.Overlay
		}{{"modal", modal.Overlay}, {"notification", note.Overlay}} {
			out, width := overlays.GetLines(item.o.Render(w, h))
			x, y := overlays.CalculatePosition(item.o.Position(), width, len(out), w, h)
			canvas.Draw(out, x, y, width, len(out), item.o.Style().GetBackground())
			samples = append(samples, capture("presentation/"+item.name, w, h, tea.NewView(canvas.String()), map[string]any{"x": x, "y": y, "width": width, "height": len(out)}))
		}
	}
	gradient := overlays.New().SetContent("hi").SetWidth(8).SetHeight(3).SetPadding(0, 0)
	gradient.SetBorderBlend(lipgloss.Color("#ff0000"), lipgloss.Color("#00ff00"), lipgloss.Color("#0000ff"))
	samples = append(samples, capture("presentation/gradient", 8, 3, tea.NewView(gradient.Render(8, 3)), map[string]any{}))
	for _, seed := range [][3]string{{"#101418", "#d7dde4", "#7aa2f7"}, {"#fafafa", "#24292f", "#0969da"}} {
		p := styles.MustPaletteFrom(lipgloss.Color(seed[0]), lipgloss.Color(seed[1]), lipgloss.Color(seed[2]))
		samples = append(samples, capture("presentation/derived", 0, 0, tea.NewView(""), map[string]any{
			"seed": seed, "bg1": styles.Hex(p.Bg1), "bg2": styles.Hex(p.Bg2), "bg3": styles.Hex(p.Bg3), "fg0": styles.Hex(p.Fg0), "fg2": styles.Hex(p.Fg2), "fg3": styles.Hex(p.Fg3), "gray": styles.Hex(p.Gray), "hero_dk": styles.Hex(p.HeroDk), "red_lt": styles.Hex(p.RedLt), "pink_dk": styles.Hex(p.PinkDk),
		}))
	}
	output(samples)
}
