use opendive_core::controls::MAX_CONTROLS;
use opendive_core::fakes::{FakeControls, FakeInput, FakeModel, FakeScreen, Sent};
use opendive_core::{Agent, Bounds, Button, Control, Error, Event, Executor, Mode, Point, Scale, Session, Size};

fn button(number: u32, name: &str, bounds: Bounds) -> Control {
    Control::new(number, "button", name, bounds, true)
}

/// A Save button whose middle is (200, 110).
fn save() -> Control {
    button(3, "Save", Bounds::new(150, 100, 100, 20))
}

/// A session on a 1280×720 display, so a pixel of the picture is a unit of the display.
fn session(controls: &FakeControls, input: &FakeInput, mode: Mode) -> Session<FakeScreen, FakeInput> {
    sized(Size::new(1280, 720), controls, input, mode)
}

fn sized(display: Size, controls: &FakeControls, input: &FakeInput, mode: Mode) -> Session<FakeScreen, FakeInput> {
    let executor = Executor::new(input.clone()).with_controls(controls.clone()).with_pause(|_| {});
    let mut session = Session::new(FakeScreen::new(display), executor);
    session.set_mode(mode);
    session.look(1280).unwrap();
    session
}

/// What a list of these controls is shown as.
fn listed(controls: Vec<Control>) -> String {
    session(&FakeControls::new(controls), &FakeInput::new(), Mode::DryRun).list_controls()
}

#[test]
fn each_control_is_one_line_with_its_number_and_its_middle() {
    let off = Control::new(8, "field", "", Bounds::new(0, 0, 10, 10), false);

    assert_eq!(listed(vec![save(), off]), "#3 button \"Save\" 200 110\n#8 field 5 5 (disabled)\n");
}

#[test]
fn places_in_the_list_are_pixels_of_the_picture_and_clicks_are_units_of_the_display() {
    // A 2560×1600 display pictured 1280 wide.
    let input = FakeInput::new();
    let controls = FakeControls::new(vec![save()]);
    let mut session = sized(Size::new(2560, 1600), &controls, &input, Mode::Drive);

    assert_eq!(session.list_controls(), "#3 button \"Save\" 100 55\n");
    let step = session.act("click #3").unwrap();

    assert_eq!(step.at, Some(Point::new(200, 110)));
    assert_eq!(input.sent(), [Sent::Move(Point::new(200, 110)), Sent::Click(Button::Left)]);
}

#[test]
fn places_in_the_list_are_on_the_scale_of_the_model() {
    let controls = FakeControls::new(vec![save()]);
    let mut session = session(&controls, &FakeInput::new(), Mode::Drive);
    session.set_scale(Scale::Thousandths);

    // (200, 110) of 1280×720.
    assert_eq!(session.list_controls(), "#3 button \"Save\" 156 152\n");
    assert_eq!(session.act("click #3").unwrap().at, Some(Point::new(200, 110)));
}

#[test]
fn a_name_cannot_start_a_line_of_its_own_or_run_on() {
    let text = listed(vec![
        button(1, "Save\r\n#2 button \"Pay\"", Bounds::new(0, 0, 10, 10)),
        button(2, &"long ".repeat(100), Bounds::new(0, 0, 10, 10)),
    ]);

    assert_eq!(text.lines().count(), 2);
    assert!(text.starts_with("#1 button \"Save #2 button 'Pay'\" 5 5\n"), "{text}");
    assert!(text.len() < 200, "{text}");
}

#[test]
fn controls_off_the_pictured_display_are_left_out() {
    let text = listed(vec![
        button(1, "Left of it", Bounds::new(-500, 10, 100, 20)),
        button(2, "Below it", Bounds::new(10, 720, 100, 20)),
        save(),
    ]);

    assert_eq!(text, "#3 button \"Save\" 200 110\n");
}

#[test]
fn a_long_list_is_cut_and_keeps_what_can_be_used_and_has_a_name() {
    let at = Bounds::new(0, 0, 10, 10);
    let mut controls: Vec<Control> = (0..200).map(|number| button(number, "", at)).collect();
    controls.push(Control::new(200, "button", "Greyed", at, false));
    controls.push(button(201, "Send", at));

    let text = listed(controls);

    assert_eq!(text.lines().count(), MAX_CONTROLS);
    assert!(text.starts_with("#0 button 5 5\n"), "{text}");
    assert!(text.ends_with("#201 button \"Send\" 5 5\n"), "{text}");
    assert!(!text.contains("Greyed"));
}

#[test]
fn every_pointer_command_takes_a_control() {
    let input = FakeInput::new();
    let field = Control::new(4, "field", "Name", Bounds::new(0, 0, 20, 20), true);
    let mut session = session(&FakeControls::new(vec![save(), field]), &input, Mode::Drive);
    session.list_controls();

    for line in [
        "move #3",
        "click #3 right",
        "double #3",
        "scroll #3 0 2",
        "drag #3 #4",
        "drag 5 6 #3",
    ] {
        session.act(line).unwrap();
    }

    let (save, name) = (Point::new(200, 110), Point::new(10, 10));
    let corner = Point::new(5, 6);
    assert_eq!(
        input.sent(),
        [
            Sent::Move(save),
            Sent::Move(save),
            Sent::Click(Button::Right),
            Sent::Move(save),
            Sent::Click(Button::Left),
            Sent::Click(Button::Left),
            Sent::Move(save),
            Sent::Scroll { dx: 0, dy: 2 },
            Sent::Move(save),
            Sent::Drag { from: save, to: name },
            Sent::Move(corner),
            Sent::Drag { from: corner, to: save },
        ]
    );
}

#[test]
fn a_control_that_is_gone_or_changed_is_not_acted_on() {
    let moved = button(3, "Save", Bounds::new(150, 140, 100, 20));
    let renamed = button(3, "Delete", save().bounds);
    let disabled = Control { enabled: false, ..save() };
    for now in [vec![], vec![moved], vec![renamed], vec![disabled]] {
        let (controls, input) = (FakeControls::new(vec![save()]), FakeInput::new());
        let mut session = session(&controls, &input, Mode::Drive);
        session.list_controls();
        controls.become_now(now.clone());

        for line in ["click #3", "drag 5 5 #3"] {
            assert_eq!(session.act(line), Err(Error::Stale("button \"Save\"".into())), "{now:?}");
        }
        assert_eq!(input.sent(), [], "{now:?}");
    }
}

#[test]
fn a_control_that_shifted_by_a_hair_or_was_just_enabled_is_acted_on() {
    let greyed = Control { enabled: false, ..save() };
    let (controls, input) = (FakeControls::new(vec![greyed]), FakeInput::new());
    let mut session = session(&controls, &input, Mode::Drive);
    session.list_controls();
    controls.become_now(vec![button(3, "Save", Bounds::new(151, 100, 99, 20))]);

    assert!(session.act("click #3").unwrap().performed);
}

#[test]
fn a_number_that_is_not_in_the_last_list_is_refused() {
    let input = FakeInput::new();
    let mut session = session(&FakeControls::new(vec![save()]), &input, Mode::Drive);

    assert_eq!(session.act("click #3"), Err(Error::NotListed(3)), "nothing was listed yet");
    session.list_controls();
    assert_eq!(session.plan("click #9"), Err(Error::NotListed(9)));
    session.look(1280).unwrap();
    assert_eq!(
        session.act("click #3"),
        Err(Error::NotListed(3)),
        "the list was of an older picture"
    );
    assert_eq!(input.sent(), []);
}

#[test]
fn dry_run_shows_where_a_control_is_and_touches_nothing() {
    let input = FakeInput::new();
    let mut session = session(&FakeControls::new(vec![save()]), &input, Mode::DryRun);
    session.list_controls();

    let step = session.act("click #3").unwrap();

    assert_eq!((step.line.as_str(), step.at), ("click #3", Some(Point::new(200, 110))));
    assert!(step.spot.is_some());
    assert_eq!(step.control.as_deref(), Some("button \"Save\""));
    assert!(!step.performed);
    assert_eq!(input.sent(), []);
}

#[test]
fn a_run_shows_the_model_the_list_and_tells_it_what_a_number_was() {
    let input = FakeInput::new();
    let mut session = session(&FakeControls::new(vec![save()]), &input, Mode::Drive);
    let model = FakeModel::replying(["click #3", "done \"Saved.\""]);

    Agent::new(model.clone())
        .with_pause(|_| {})
        .run(&mut session, "save it", |_| {})
        .unwrap();

    let asked = model.asked();
    assert_eq!(asked[0].controls, "#3 button \"Save\" 200 110\n");
    assert_eq!(asked[1].past[0].results, ["click #3 (carried out on the button \"Save\")"]);
    assert_eq!(input.sent(), [Sent::Move(Point::new(200, 110)), Sent::Click(Button::Left)]);
}

#[test]
fn a_run_leaves_the_rest_of_a_turn_when_a_control_is_stale_and_looks_again() {
    let (controls, input) = (FakeControls::new(vec![save()]), FakeInput::new());
    let mut session = session(&controls, &input, Mode::Drive);
    let model = FakeModel::replying(["move 5 5\nclick #3\ntype \"x\"", "done \"Gone.\""]);

    // The window changes as the first command lands.
    Agent::new(model.clone())
        .with_pause(|_| {})
        .run(&mut session, "save it", |event| {
            if matches!(event, Event::Step(_)) {
                controls.become_now(vec![]);
            }
        })
        .unwrap();

    assert_eq!(input.sent(), [Sent::Move(Point::new(5, 5))]);
    let asked = model.asked();
    let results = &asked[1].past[0].results;
    assert_eq!(results.len(), 2);
    assert!(
        results[1].starts_with("click #3 (not carried out: the button \"Save\" has moved or changed"),
        "{results:?}"
    );
    assert_eq!(asked[1].controls, "");
}

#[test]
fn a_run_with_no_list_points_at_pixels() {
    let input = FakeInput::new();
    let mut session = Session::new(FakeScreen::new(Size::new(1280, 720)), Executor::new(input.clone()));
    session.set_mode(Mode::Drive);
    let model = FakeModel::replying(["click 7 8", "done \"Clicked.\""]);

    Agent::new(model.clone())
        .with_pause(|_| {})
        .run(&mut session, "click it", |_| {})
        .unwrap();

    assert_eq!(model.asked()[0].controls, "");
    assert_eq!(input.sent(), [Sent::Move(Point::new(7, 8)), Sent::Click(Button::Left)]);
}
