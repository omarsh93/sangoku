use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::game::{GameMode, GameState, ProvinceId, WarlordId, GRID_COLS, GRID_ROWS};

fn warlord_color(wid: Option<WarlordId>) -> Color {
    match wid {
        Some(WarlordId::CaoCao) => Color::Rgb(220, 50, 50),
        Some(WarlordId::LiuBei) => Color::Rgb(50, 180, 80),
        Some(WarlordId::SunQuan) => Color::Rgb(50, 100, 220),
        Some(WarlordId::DongZhuo) => Color::Rgb(180, 50, 180),
        None => Color::Gray,
    }
}

fn fmt_troops(n: u32) -> String {
    if n >= 1_000_000 {
        format!("{}M", n / 1_000_000)
    } else if n >= 10_000 {
        format!("{}k", n / 1_000)
    } else {
        format!("{:>4}", n)
    }
}

fn visual_width(s: &str) -> usize {
    s.chars()
        .map(|c| {
            let code = c as u32;
            if (0x1100..=0x115F).contains(&code)
                || (0x2E80..=0x9FFF).contains(&code)
                || (0xAC00..=0xD7AF).contains(&code)
                || (0xF900..=0xFAFF).contains(&code)
                || (0xFE30..=0xFE6F).contains(&code)
                || (0xFF01..=0xFF60).contains(&code)
            {
                2
            } else {
                1
            }
        })
        .sum()
}

fn build_cell_lines(pid: ProvinceId, game: &GameState, selected: bool) -> (Vec<Span<'static>>, Vec<Span<'static>>) {
    let province = game.get_province(pid);
    let color = warlord_color(province.owner);

    let (name_spans, name_w) = if selected {
        let n = format!("▶ {} ◀", province.id.name_ja());
        let w = visual_width(&n);
        (vec![Span::styled(n, Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))], w)
    } else {
        let n = province.id.name_ja();
        (vec![Span::styled(n, Style::default().fg(color).add_modifier(Modifier::BOLD))], 4)
    };

    let troops_str = fmt_troops(province.troops);
    let (owner_spans, owner_w) = match province.owner {
        Some(wid) => {
            let s = format!("{}{}", wid.short_ja(), troops_str);
            let w = visual_width(&s);
            (vec![Span::styled(s, Style::default().fg(color))], w)
        }
        None => {
            let w = visual_width(&troops_str);
            (vec![Span::styled(troops_str, Style::default().fg(Color::Gray))], w)
        }
    };

    let min_name_w = 6;
    let min_owner_w = 6;
    let name_pad = if name_w < min_name_w { min_name_w - name_w } else { 0 };
    let owner_pad = if owner_w < min_owner_w { min_owner_w - owner_w } else { 0 };

    let mut name_line = Vec::new();
    for s in name_spans {
        name_line.push(s);
    }
    if name_pad > 0 {
        name_line.push(Span::raw(" ".repeat(name_pad)));
    }

    let mut owner_line = Vec::new();
    for s in owner_spans {
        owner_line.push(s);
    }
    if owner_pad > 0 {
        owner_line.push(Span::raw(" ".repeat(owner_pad)));
    }

    (name_line, owner_line)
}

fn render_map_area(f: &mut Frame, area: Rect, game: &GameState) {
    let map_block = Block::default()
        .borders(Borders::ALL)
        .title(" 三国志 国盗り合戦 ")
        .title_alignment(Alignment::Center)
        .border_style(Style::default().fg(Color::DarkGray));

    let inner = map_block.inner(area);
    f.render_widget(map_block, area);

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(""));

    for row in 0..GRID_ROWS {
        let mut name_line: Vec<Span> = Vec::new();
        let mut troops_line: Vec<Span> = Vec::new();

        name_line.push(Span::raw(" "));

        for col in 0..GRID_COLS {
            if let Some(province) = game.find_province_at(row, col) {
                let sel = province.id == game.selected;
                let (n_spans, t_spans) = build_cell_lines(province.id, game, sel);

                for s in n_spans {
                    name_line.push(s);
                }
                name_line.push(Span::raw("  "));

                for s in t_spans {
                    troops_line.push(s);
                }
                troops_line.push(Span::raw("  "));
            }
        }

        if name_line.len() > 1 {
            lines.push(Line::from(name_line));
            lines.push(Line::from(troops_line));
            lines.push(Line::from(""));
        }
    }

    let para = Paragraph::new(lines);
    f.render_widget(para, inner);
}

pub fn render(f: &mut Frame, game: &GameState) {
    let size = f.area();
    if size.width < 60 || size.height < 18 {
        let msg = format!("端末が小さすぎます: {}x{} (最小: 60x18)", size.width, size.height);
        f.render_widget(
            Paragraph::new(msg).block(Block::default().borders(Borders::ALL).title("三国志")),
            size,
        );
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(8)])
        .split(size);

    render_map_area(f, chunks[0], game);
    render_status(f, chunks[1], game);

    if let GameMode::GameOver { winner } = &game.mode {
        render_game_over(f, size, *winner);
    }
}

fn render_status(f: &mut Frame, area: Rect, game: &GameState) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" 情報 ")
        .border_style(Style::default().fg(Color::DarkGray));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(inner);

    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1), Constraint::Length(1), Constraint::Min(0)])
        .split(chunks[0]);

    let player = game.get_warlord(WarlordId::CaoCao);
    let turn_line = Line::from(vec![
        Span::styled(format!("ターン {} ", game.turn), Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw("| "),
        Span::styled("曹操", Style::default().fg(warlord_color(Some(WarlordId::CaoCao))).add_modifier(Modifier::BOLD)),
        Span::raw(format!(" | 金: {} | 領地: {}", player.gold, game.province_count(WarlordId::CaoCao))),
    ]);
    f.render_widget(Paragraph::new(turn_line), left_chunks[0]);

    let sel = game.get_province(game.selected);
    let sel_owner = match sel.owner {
        Some(wid) => wid.name_ja(),
        None => "無主",
    };
    let sel_color = warlord_color(sel.owner);
    let sel_line = Line::from(vec![
        Span::styled("選択: ", Style::default().fg(Color::Gray)),
        Span::styled(sel.id.name_ja(), Style::default().fg(sel_color).add_modifier(Modifier::BOLD)),
        Span::raw(format!(" ({}) 兵: {} 収入: {}", sel_owner, sel.troops, sel.income)),
    ]);
    f.render_widget(Paragraph::new(sel_line), left_chunks[1]);

    // Warlord status line
    let mut status_spans = Vec::new();
    for &wid in &[WarlordId::CaoCao, WarlordId::LiuBei, WarlordId::SunQuan, WarlordId::DongZhuo] {
        if game.province_count(wid) > 0 {
            status_spans.push(Span::styled(
                format!("[{}: {}領] ", wid.short_ja(), game.province_count(wid)),
                Style::default().fg(warlord_color(Some(wid))),
            ));
        } else {
            status_spans.push(Span::styled(
                format!("[{}:滅] ", wid.short_ja()),
                Style::default().fg(Color::DarkGray),
            ));
        }
    }
    f.render_widget(Paragraph::new(Line::from(status_spans)), left_chunks[2]);

    let controls = Line::from(vec![
        Span::styled(" [R]募兵 ", Style::default().fg(Color::Green)),
        Span::styled(" [A]攻撃 ", Style::default().fg(Color::Red)),
        Span::styled(" [M]移動 ", Style::default().fg(Color::Yellow)),
        Span::styled(" [T]回合終 ", Style::default().fg(Color::Cyan)),
        Span::styled(" [Tab/矢印]選択 ", Style::default().fg(Color::Gray)),
    ]);
    f.render_widget(Paragraph::new(controls), left_chunks[3]);

    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0)])
        .split(chunks[1]);

    let msgs: Vec<Line> = game.messages.iter()
        .rev()
        .take(4)
        .map(|m| {
            let style = if m.starts_with("---") {
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
            } else if m.contains("勝利") || m.contains("占領") || m.contains("攻略") {
                Style::default().fg(Color::Green)
            } else if m.contains("敗北") || m.contains("滅亡") {
                Style::default().fg(Color::Red)
            } else if m.contains("🎉") {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            Line::from(Span::styled(m.as_str(), style))
        })
        .collect();

    f.render_widget(
        Paragraph::new(msgs).wrap(Wrap { trim: false }),
        right_chunks[0],
    );

}

fn render_game_over(f: &mut Frame, area: Rect, winner: Option<WarlordId>) {
    let text: String = match winner {
        Some(WarlordId::CaoCao) => "🎉 天下統一! 曹操の勝利! 🎉\n\nQキーで終了".to_string(),
        Some(wid) => format!("{} が天下を統一した...\n\nQキーで終了", wid.name_ja()),
        None => "全ての勢力が滅亡した...\n\nQキーで終了".to_string(),
    };

    let style = match winner {
        Some(WarlordId::CaoCao) => Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        _ => Style::default().fg(Color::Red),
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD))
        .title("GAME OVER");

    let para = Paragraph::new(Text::from(Line::from(Span::styled(text, style))))
        .block(block)
        .alignment(Alignment::Center);

    let overlay = Rect::new(
        area.x + area.width / 4,
        area.y + area.height / 3,
        area.width / 2,
        6,
    );
    f.render_widget(para, overlay);
}
