// Package flexbox records the public output of a pinned grid after each test render.
package flexbox

import (
	"encoding/json"
	"fmt"
	"image"
	"image/color"
	"os"
	"strings"

	"charm.land/lipgloss/v2"
	"github.com/charmbracelet/x/ansi"
)

type capturedPaint struct {
	Link           string   `json:"link,omitempty"`
	Underline      int      `json:"underline,omitempty"`
	Strike         bool     `json:"strike,omitempty"`
	Bold           bool     `json:"bold,omitempty"`
	Foreground     string   `json:"fg,omitempty"`
	Background     string   `json:"bg,omitempty"`
	UnderlineColor string   `json:"ulcolor,omitempty"`
	Gradient       []string `json:"gradient,omitempty"`
}

func hex(c color.Color) string {
	if _, none := c.(lipgloss.NoColor); none || c == nil {
		return ""
	}
	r, g, b, _ := c.RGBA()
	return fmt.Sprintf("%02x%02x%02x", r>>8, g>>8, b>>8)
}
func capturePaint(v lipgloss.Style) *capturedPaint {
	if os.Getenv("LAYOUT_STYLES") == "" {
		return nil
	}
	link, params := v.GetHyperlink()
	if link != "" {
		link = params + ";" + link
	}
	u := 0
	if v.GetUnderline() {
		u = int(v.GetUnderlineStyle())
		if u == 0 {
			u = 1
		}
	}
	var gradient []string
	for _, c := range v.GetBorderForegroundBlend() {
		gradient = append(gradient, hex(c))
	}
	return &capturedPaint{link, u, v.GetStrikethrough(), v.GetBold(), hex(v.GetForeground()), hex(v.GetBackground()), hex(v.GetUnderlineColor()), gradient}
}

type capturedStyle struct {
	Paint       *capturedPaint `json:"paint,omitempty"`
	Border      string         `json:"border,omitempty"`
	Margin      [4]int         `json:"margin"`
	Padding     [4]int         `json:"padding"`
	Align       [2]int         `json:"align"`
	OwnAlign    [2]bool        `json:"own_align"`
	PaddingChar rune           `json:"padding_char,omitempty"`
	MarginChar  rune           `json:"margin_char,omitempty"`
	Passing     bool           `json:"pass,omitempty"`
}

func captureStyle(s styling) capturedStyle {
	v := s.own
	return capturedStyle{capturePaint(v), v.GetBorderStyle().TopLeft, [4]int{v.GetMarginLeft(), v.GetMarginRight(), v.GetMarginTop(), v.GetMarginBottom()}, [4]int{v.GetPaddingLeft(), v.GetPaddingRight(), v.GetPaddingTop(), v.GetPaddingBottom()}, [2]int{int(v.GetAlignHorizontal() * 2), int(v.GetAlignVertical() * 2)}, [2]bool{v.Inherit(lipgloss.NewStyle().Align(.25, .25)).GetAlignHorizontal() != .25, v.Inherit(lipgloss.NewStyle().Align(.25, .25)).GetAlignVertical() != .25}, v.GetPaddingChar(), v.GetMarginChar(), s.passing}
}

type capturedCell struct {
	Ratio  [2]int        `json:"ratio"`
	Min    [2]int        `json:"min"`
	Fixed  [2]int        `json:"fixed"`
	Text   string        `json:"text,omitempty"`
	Style  capturedStyle `json:"style"`
	Bounds [4]int        `json:"bounds"`
	Inner  [4]int        `json:"inner"`
}
type capturedTrack struct {
	Fixed  int            `json:"fixed"`
	Style  capturedStyle  `json:"style"`
	Cells  []capturedCell `json:"cells"`
	Bounds [4]int         `json:"bounds"`
}
type capturedFrame struct {
	W       int             `json:"width"`
	H       int             `json:"height"`
	Columns bool            `json:"columns,omitempty"`
	Lock    int             `json:"lock,omitempty"`
	Align   int             `json:"align"`
	Style   capturedStyle   `json:"style"`
	Tracks  []capturedTrack `json:"tracks"`
	Frame   string          `json:"frame"`
}

func observationText(text string) string {
	if os.Getenv("LAYOUT_STYLES") != "" {
		return text
	}
	return ansi.Strip(text)
}
func coords(r image.Rectangle) [4]int { return [4]int{r.Min.X, r.Min.Y, r.Max.X, r.Max.Y} }
func captureTrack(fixed int, style styling, cells []*Cell, r image.Rectangle) capturedTrack {
	t := capturedTrack{fixed, captureStyle(style), []capturedCell{}, coords(r)}
	for _, c := range cells {
		t.Cells = append(t.Cells, capturedCell{[2]int{c.ratioX, c.ratioY}, [2]int{c.minWidth, c.minHeight}, [2]int{c.fixedWidth, c.fixedHeight}, observationText(c.key.content), captureStyle(c.style), coords(c.GetBounds()), coords(c.GetContentBounds())})
	}
	return t
}
func saveLayout(s capturedFrame) {
	path := os.Getenv("LAYOUT_OBSERVATIONS")
	if path == "" {
		return
	}
	f, err := os.OpenFile(path, os.O_CREATE|os.O_APPEND|os.O_WRONLY, 0600)
	if err != nil {
		panic(err)
	}
	defer f.Close()
	if err := json.NewEncoder(f).Encode(s); err != nil {
		panic(err)
	}
}
func observeVertical(b *FlexBox) {
	if os.Getenv("LAYOUT_OBSERVATIONS") == "" {
		return
	}
	s := capturedFrame{b.width, b.height, false, b.fixedRowHeight, int(b.rowAlign * 2), captureStyle(b.style), []capturedTrack{}, observationText(b.out)}
	for _, r := range b.rows {
		s.Tracks = append(s.Tracks, captureTrack(r.fixedHeight, r.style, r.cells, r.GetBounds()))
	}
	saveLayout(s)
}
func observeHorizontal(b *HorizontalFlexBox) {
	if os.Getenv("LAYOUT_OBSERVATIONS") == "" {
		return
	}
	s := capturedFrame{b.width, b.height, true, b.fixedColumnWidth, int(b.columnAlign * 2), captureStyle(b.style), []capturedTrack{}, observationText(b.out)}
	for _, c := range b.columns {
		s.Tracks = append(s.Tracks, captureTrack(c.fixedWidth, c.style, c.cells, c.GetBounds()))
	}
	saveLayout(s)
}

func observeCell(c *Cell, output []string) {
	if os.Getenv("LAYOUT_OBSERVATIONS") == "" {
		return
	}
	area := image.Rect(0, 0, c.width, c.height)
	t := captureTrack(0, styling{}, []*Cell{c}, area)
	t.Cells[0].Bounds = coords(area)
	s := capturedFrame{c.width, c.height, false, 0, 0, captureStyle(styling{}), []capturedTrack{t}, observationText(strings.Join(output, "\n"))}
	saveLayout(s)
}
