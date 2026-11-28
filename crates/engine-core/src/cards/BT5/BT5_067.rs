//! BT5-067 Infermon（インフェルモン） — Black Digimon, Lv.5, DP 6000, play cost 7, Ultimate, [Unidentified],
//! Unknown.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: Your [Keramon] can digivolve into this card in your hand for a memory cost of 4,
//!         ignoring this card's digivolution requirements.
//! Inherited: [On Deletion] You may play 1 [Diaboromon] Token without paying its memory cost.
//!            (Diaboromon Tokens are level 6 white Digimon with a memory cost of 14, 3000 DP, and
//!            are Mega form, Unidentified type, and Unknown attribute.)
//! Security: (none)
//!
//! - effect (N6) `conditional_digivolve_from`: a self-printed ALTERNATE digivolve line on this
//!   in-hand card — your [Keramon] may digivolve into Infermon for cost 4, ignoring its
//!   requirements. Board-UNconditional (`condition: |_| true`); scanned on the in-hand Infermon
//!   in `Sim::digivolve_costs`. The legal SOURCE is a battle-area [Keramon] (Q1342: NOT breeding;
//!   Q1344: works under effect-driven digivolve too — both automatic since `digivolve_costs` only
//!   scans battle-area sources). `from_name: Some("ケラモン")` is a bare-bracket exact-name match.
//! - inherited `[On Deletion]` (W2): an optional "you may play 1 [Diaboromon] Token without paying
//!   its memory cost" at `ActiveAt::Inherited` (fires from under a deleted carrier, §4-15-2) →
//!   labeled yes/no gate then `Op::CreateToken { token: "BT2-Diaboromon-Token", count: 1 }` (the
//!   existing token def, identical stats).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_067::TOKEN_GATE;

fn on_deletion_token(ctx: &ActivationCtx) -> RunResult {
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
    number: "BT5-067",
    name: "インフェルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Unknown,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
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
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::EffectBox,
        from_name: Some("ケラモン"), // bare "[Keramon]" — exact-name (alias-aware)
        from_name_contains: None,
        from_pred: None,
        cost: 4,
        condition: |_| true, // board-unconditional
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] You may play 1 [Diaboromon] Token without paying its memory cost. (Diaboromon Tokens are level 6 white Digimon with a memory cost of 14, 3000 DP, and are Mega form, Unidentified type, and Unknown attribute.)",
            "【消滅時】「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン1体をコストを支払わずに登場できる。",
            "【消滅時】使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
            "【消灭时】可以不支付费用登场1张“超恶魔兽”（数码宝贝・费用14・Lv.6・白・究极体・不明・种族不明・DP3000）的替代卡。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_token(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt2_diaboromon_token::CARD as TOKEN;

    // A [Keramon] (Lv.3) — NOT a valid printed-line source (the printed line wants Black Lv.4), so
    // the only way it digivolves into Infermon is the N6 conditional line.
    static KERAMON: CardDef = CardDef {
        number: "T-KER",
        name: "ケラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A big attacker to delete an Infermon-carrying stack in battle (for the inherited box test).
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // N6: a battle-area [Keramon] digivolves into Infermon for cost 4 (ignoring the printed
    // Black Lv.4 requirement).
    #[test]
    fn keramon_digivolves_into_infermon_for_cost_4() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &KERAMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-KER"], false)); // the Keramon source
        g.players[0].hand = vec!["BT5-067".into()];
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 4, "the conditional cost-4 line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("BT5-067"),
            "Keramon digivolved into Infermon"
        );
    }

    // Inherited [On Deletion]: with Infermon as a digivolution card under a deleted Digimon,
    // its buried box plays a [Diaboromon] Token when the carrier is deleted in battle.
    #[test]
    fn inherited_on_deletion_plays_a_token() {
        let reg = Registry::new(vec![&CARD, &TOKEN, &KERAMON, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks p0's stack
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        // p0's stack: Infermon (under) with a small top — deleting it buries Infermon's [On Deletion].
        g.players[0]
            .battle
            .push(stack_of(1, &["BT5-067", "T-KER"], true)); // suspended ⇒ attackable
        g.players[1].battle.push(stack_of(10, &["T-BIG"], false)); // 15000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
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
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // the stack was deleted in battle
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT2-Diaboromon-Token")),
            "the inherited [On Deletion] played a [Diaboromon] Token"
        );
    }
}
