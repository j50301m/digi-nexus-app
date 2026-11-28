//! BT5-025 Paledramon（ペイルドラモン） — Blue Digimon, Lv.4, DP 4000, play cost 5, Champion, [Dragon], Data.
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [When Digivolving] Trash up to 2 digivolution cards from the bottom of 1 of your
//!         opponent's Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! `[When Digivolving]`: a labeled pick of 1 opponent Digimon, then trash up to 2 of its BOTTOM
//! digivolution cards (`Op::TrashBottomDigivolution { count: Declared::UpTo(2) }` — already trashes from the bottom
//! capped at available; "up to 2" = min(2, under-cards), the active top is never trashed). The trash
//! funnels through the §4-3-2 under-count choke, so it feeds BT5-022/Joe-Kido reactors on the
//! controller's side (engine-side; no extra wiring). No opponent Digimon ⇒ no-op.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_025::TARGET_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
        iid: target,
        count: Declared::UpTo(2),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-025",
    name: "ペイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Trash up to 2 digivolution cards from the bottom of 1 of your opponent's Digimon.",
            "【進化時】相手のデジモン1体の進化元を、下から2枚まで破棄する。",
            "【進化時】從最下面廢除對方1隻數碼寶貝的進化元卡至多2張。",
            "【进化时】丢弃对方1只数码宝贝最下方的最多2张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE3: CardDef = CardDef {
        number: "T-BASE3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static U: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_TOP: CardDef = CardDef {
        number: "T-FTOP",
        name: "Foetopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn trashes_two_bottom_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &BASE3, &U, &FOE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BASE3"]));
        g.players[0].hand = vec!["BT5-025".into()];
        g.players[0].deck = vec!["T-BASE3".into()];
        // Opponent stack: [U, U, FoeTop] — bottom 2 (the two U) get trashed, the top survives.
        g.players[1]
            .battle
            .push(inst(10, &["T-U", "T-U", "T-FTOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe survives");
        assert_eq!(
            foe.stack(),
            vec!["T-FTOP".to_string()],
            "2 bottom under-cards trashed, top kept"
        );
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-U").count(),
            2,
            "the two bottom digivolution cards are in the trash"
        );
    }

    #[test]
    fn trashes_fewer_when_only_one_under_card() {
        let reg = Registry::new(vec![&CARD, &BASE3, &U, &FOE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BASE3"]));
        g.players[0].hand = vec!["BT5-025".into()];
        g.players[0].deck = vec!["T-BASE3".into()];
        // Opponent stack with only 1 under-card → "up to 2" trashes just 1.
        g.players[1].battle.push(inst(10, &["T-U", "T-FTOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let foe = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("survives");
        assert_eq!(
            foe.stack(),
            vec!["T-FTOP".to_string()],
            "the single under-card trashed"
        );
    }
}
