use ratatui::{
    layout::Constraint,
    style::{Color, Modifier, Style},
    text::Text,
    widgets::{Block, Borders, Cell, Row, Table, TableState},
    Frame,
};

pub struct StyledTable<'a> {
    title: &'a str,
    headers: Vec<&'a str>,
    rows: Vec<Vec<String>>,
    widths: Vec<Constraint>,
    selected: Option<usize>,
}

impl<'a> StyledTable<'a> {
    pub fn new(title: &'a str, headers: Vec<&'a str>) -> Self {
        let widths = vec![Constraint::Percentage(100 / headers.len() as u16); headers.len()];
        Self {
            title,
            headers,
            rows: Vec::new(),
            widths,
            selected: None,
        }
    }

    pub fn rows(mut self, rows: Vec<Vec<String>>) -> Self {
        self.rows = rows;
        self
    }

    pub fn widths(mut self, widths: Vec<Constraint>) -> Self {
        self.widths = widths;
        self
    }

    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn render(self, f: &mut Frame, area: ratatui::layout::Rect) {
        let header_cells = self.headers.iter().map(|h| {
            Cell::from(*h).style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
        });
        let header = Row::new(header_cells).height(1).bottom_margin(1);

        let rows = self.rows.iter().map(|item| {
            let cells = item.iter().map(|c| Cell::from(Text::from(c.clone())));
            Row::new(cells).height(1)
        });

        let table = Table::new(rows, &self.widths)
            .header(header)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(self.title)
                    .border_style(Style::default().fg(Color::Cyan)),
            )
            .row_highlight_style(
                Style::default()
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol(">> ");

        let mut state = TableState::default();
        state.select(self.selected);
        f.render_stateful_widget(table, area, &mut state);
    }
}

pub fn render_simple_table(
    f: &mut Frame,
    area: ratatui::layout::Rect,
    title: &str,
    headers: Vec<&str>,
    rows: Vec<Vec<String>>,
    selected: usize,
) {
    let widths: Vec<Constraint> = headers
        .iter()
        .map(|_| Constraint::Percentage(100 / headers.len() as u16))
        .collect();

    StyledTable::new(title, headers)
        .rows(rows)
        .widths(widths)
        .selected(selected)
        .render(f, area);
}
