use macroquad::prelude::*;

mod chaikin;
use chaikin::*;

#[macroquad::main("My chaikin version")]
async fn main() {
    let mut points: Vec<Vec2> = Vec::new();
    let mut tmp_points: Vec<Vec2> = Vec::new();
    let mut started = false;
    let mut step = 0;
    let mut timer = get_time();

    loop {
        clear_background(BLACK);

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        if is_key_pressed(KeyCode::Delete) {
            started = false;
            step = 0;
            points = vec![];
        }

        if is_key_pressed(KeyCode::Enter) && points.len() > 1 {
            started = true
        }

        if is_mouse_button_pressed(MouseButton::Left) && !started {
            let (x, y) = mouse_position();
            points.push(Vec2 { x: x, y: y });
        }

        for point in points.iter() {
            draw_circle_lines(point.x, point.y, 5.0, 1. ,Color::from_rgba(55, 100, 100, 255));
        }

        if started {
            if step < 7 && get_time() > timer + 0.5 {
                tmp_points = chaikin(&points, step);
                step += 1;
                timer = get_time();
            }

            if step >= 7 {
                tmp_points = points.clone();
                timer = get_time();
                step = 0;
            }

            for i in 0..tmp_points.len() - 1 {
                let p1 = tmp_points[i];
                let p2 = tmp_points[i + 1];
                draw_line(p1.x, p1.y, p2.x, p2.y, 2.0, BLUE);
            }
        }

        next_frame().await;
    }
}




/* ---------- unit tests ---------- */
#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::*;

    fn p(x: f32, y: f32) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn empty_input_returns_empty() {
        let pts = vec![];

        let result = chaikin(&pts, 1);

        assert!(result.is_empty());
    }

    #[test]
    fn one_point_returns_same_point() {
        let pts = vec![p(10.0, 20.0)];

        let result = chaikin(&pts, 1);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0], p(10.0, 20.0));
    }

    #[test]
    fn two_points_generate_four_points() {
        let pts = vec![p(0.0, 0.0), p(100.0, 0.0)];

        let result = chaikin(&pts, 1);

        assert_eq!(result.len(), 4);
    }

    #[test]
    fn three_points_generate_six_points() {
        let pts = vec![
            p(0.0, 0.0),
            p(100.0, 0.0),
            p(100.0, 100.0),
        ];

        let result = chaikin(&pts, 1);

        assert_eq!(result.len(), 6);
    }

    #[test]
    fn first_point_is_preserved() {
        let pts = vec![
            p(0.0, 0.0),
            p(50.0, 50.0),
            p(100.0, 0.0),
        ];

        let result = chaikin(&pts, 1);

        assert_eq!(result.first(), Some(&pts[0]));
    }

    #[test]
    fn last_point_is_preserved() {
        let pts = vec![
            p(0.0, 0.0),
            p(50.0, 50.0),
            p(100.0, 0.0),
        ];

        let result = chaikin(&pts, 1);

        assert_eq!(result.last(), Some(&pts[2]));
    }

    #[test]
    fn horizontal_line_coordinates() {
        let pts = vec![
            p(0.0, 0.0),
            p(100.0, 0.0),
        ];

        let result = chaikin(&pts, 1);

        assert_eq!(result[1], p(25.0, 0.0));
        assert_eq!(result[2], p(75.0, 0.0));
    }

    #[test]
    fn vertical_line_coordinates() {
        let pts = vec![
            p(0.0, 0.0),
            p(0.0, 100.0),
        ];

        let result = chaikin(&pts, 1);

        assert_eq!(result[1], p(0.0, 25.0));
        assert_eq!(result[2], p(0.0, 75.0));
    }

    #[test]
    fn multiple_iterations_do_not_return_empty() {
        let pts = vec![
            p(0.0, 0.0),
            p(100.0, 0.0),
            p(100.0, 100.0),
            p(0.0, 100.0),
        ];

        let result = chaikin(&pts, 5);

        assert!(!result.is_empty());
    }

    #[test]
    fn all_points_remain_inside_original_bounds() {
        let pts = vec![
            p(0.0, 0.0),
            p(100.0, 0.0),
            p(100.0, 100.0),
            p(0.0, 100.0),
        ];

        let result = chaikin(&pts, 3);

        for point in result {
            assert!(point.x >= 0.0);
            assert!(point.x <= 100.0);
            assert!(point.y >= 0.0);
            assert!(point.y <= 100.0);
        }
    }
}