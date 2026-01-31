use ratatui::{
    layout::Rect,
    style::{Color, Style},
    symbols,
    text::Span,
    widgets::{Axis, BarChart, Block, Borders, Chart, Dataset, GraphType},
    Frame,
};

pub fn render_bar_chart(
    f: &mut Frame,
    area: Rect,
    title: &str,
    data: &[(&str, u64)],
) {
    let bar_chart = BarChart::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(title)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .data(data)
        .bar_width(5)
        .bar_gap(2)
        .bar_style(Style::default().fg(Color::Green))
        .value_style(Style::default().fg(Color::White));

    f.render_widget(bar_chart, area);
}

pub fn render_sparkline_chart(
    f: &mut Frame,
    area: Rect,
    title: &str,
    data: &[(f64, f64)],
    x_label: &str,
    y_label: &str,
) {
    if data.is_empty() {
        let block = Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_style(Style::default().fg(Color::Cyan));
        f.render_widget(block, area);
        return;
    }

    let x_max = data.iter().map(|(x, _)| *x).fold(0.0_f64, f64::max);
    let y_max = data.iter().map(|(_, y)| *y).fold(0.0_f64, f64::max);

    let dataset = Dataset::default()
        .marker(symbols::Marker::Braille)
        .graph_type(GraphType::Line)
        .style(Style::default().fg(Color::Cyan))
        .data(data);

    let chart = Chart::new(vec![dataset])
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(title)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .x_axis(
            Axis::default()
                .title(Span::raw(x_label))
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, x_max.max(1.0)])
                .labels(vec![
                    Span::raw("0"),
                    Span::raw(format!("{:.0}", x_max / 2.0)),
                    Span::raw(format!("{:.0}", x_max)),
                ]),
        )
        .y_axis(
            Axis::default()
                .title(Span::raw(y_label))
                .style(Style::default().fg(Color::Gray))
                .bounds([0.0, y_max.max(1.0)])
                .labels(vec![
                    Span::raw("0"),
                    Span::raw(format!("{:.0}", y_max / 2.0)),
                    Span::raw(format!("{:.0}", y_max)),
                ]),
        );

    f.render_widget(chart, area);
}

pub fn render_horizontal_bar(f: &mut Frame, area: Rect, label: &str, value: f64, max: f64, color: Color) {
    let percentage = if max > 0.0 { value / max } else { 0.0 };
    let bar_width = ((area.width as f64 - label.len() as f64 - 10.0) * percentage) as u16;

    let bar = format!(
        "{}: {} {}",
        label,
        "█".repeat(bar_width as usize),
        format!("{:.1}", value)
    );

    let paragraph = ratatui::widgets::Paragraph::new(bar)
        .style(Style::default().fg(color));

    f.render_widget(paragraph, area);
}
