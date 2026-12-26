// Command palettes serializes the registry in order after applying the theme cascade.
package main

import (
	"encoding/json"
	"image/color"
	"os"
	"reflect"

	"github.com/tmctec/tuiframework/styles"
)

func main() {
	palettes := make([]map[string]any, 0, len(styles.AllThemes))
	for _, theme := range styles.AllThemes {
		value := reflect.ValueOf(theme.Palette)
		fields := map[string]any{}
		for i := 0; i < value.NumField(); i++ {
			name := value.Type().Field(i).Name
			field := value.Field(i).Interface()
			switch v := field.(type) {
			case color.Color:
				fields[name] = styles.Hex(v)
			case [2]color.Color:
				fields[name] = []string{styles.Hex(v[0]), styles.Hex(v[1])}
			default:
				fields[name] = field
			}
		}
		palettes = append(palettes, fields)
	}
	out := json.NewEncoder(os.Stdout)
	out.SetIndent("", "  ")
	if err := out.Encode(palettes); err != nil {
		panic(err)
	}
}
