//! BT5-084 Diaboromon（ディアボロモン） — White Digimon, Lv.6, DP 11000, play cost 11, Mega, [Unidentified],
//! Unknown.
//! Digivolve: Black Lv.5: Cost 3.
//! Effect: [When Digivolving] You may play 1 [Diaboromon] Token without paying its memory cost.
//!         (Diaboromon Tokens are level 6 white Digimon with a memory cost of 14, 3000 DP, and are
//!         Mega form, Unidentified type, and Unknown attribute.)
//! Inherited: (none)
//! Security: (none)
//!
//! NB the card is WHITE but its digivolve SOURCE is BLACK ("Black 3 from Lv.5", the Diaboromon
//! line is black-sourced) — `colors: &[White]`, the digivolve line `colors: &[Black]`.
//!
//! `[When Digivolving]` (W2): an optional "you may" → labeled yes/no gate, then create 1
//! [Diaboromon] Token (`Op::CreateToken { token: "BT2-Diaboromon-Token", count: 1 }` — the
//! existing token def, identical stats). Q1353: Diaboromon Tokens are WHITE, so they meet a white
//! colour requirement (automatic — the token def is `colors: &[White]`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_084::TOKEN_GATE;

fn when_digivolving_token(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&TOKEN_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "BT2-Diaboromon-Token".into(),
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-084",
    name: "ディアボロモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black], // the card is white, but its digivolve source is BLACK
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::UNIDENTIFIED],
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
            "[When Digivolving] You may play 1 [Diaboromon] Token without paying its memory cost. (Diaboromon Tokens are level 6 white Digimon with a memory cost of 14, 3000 DP, and are Mega form, Unidentified type, and Unknown attribute.)",
            "【進化時】「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン1体をコストを支払わずに登場できる。",
            "【進化時】使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
            "【进化时】可以不支付费用登场1张“超恶魔兽”（数码宝贝・费用14・Lv.6・白・究极体・不明・种族不明・DP3000）的替代卡。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_token(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt2_diaboromon_token::CARD as TOKEN;

    // A Black Lv.5 source to digivolve into Diaboromon (cost 3).
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Digivolving a Black Lv.5 into Diaboromon: opting in creates a [Diaboromon] Token.
    #[test]
    fn when_digivolving_creates_a_diaboromon_token() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &SRC, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-SRC"])); // the Black Lv.5 source
        g.players[0].hand = vec!["BT5-084".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the token
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the Black Lv.5 cost-3 line was paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT2-Diaboromon-Token")),
            "a [Diaboromon] Token was created"
        );
    }

    // Declining the "you may" creates no token.
    #[test]
    fn declining_creates_no_token() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &SRC, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT5-084".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| i.stack_top().map(String::as_str) != Some("BT2-Diaboromon-Token")),
            "no token created on decline"
        );
    }
}
