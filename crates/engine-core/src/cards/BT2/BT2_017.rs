//! BT2-017 WarGrowlmon（メガログラウモン） — digimon / red / Lv.5 / DP 8000 / play 8 / Ultimate / Virus / [Cyborg].
//! Digivolve: colors red; cost 3; level 4.
//! Effect: 【進化時】赤の自分のテイマーがいるとき、DP3000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【自分のターン】相手のトラッシュが5枚以上の間、このデジモンのDPを+1000する。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_017::DELETE_PICK;

/// "you have a red Tamer in play" — any battle-area top card that is a Tamer with Red in its colors.
fn has_red_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Red))
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    if !has_red_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT2-017",
    name: "メガログラウモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::CYBORG],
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
            "[When Digivolving] If you have a red Tamer in play, delete 1 of your opponent's Digimon with 3000 DP or less.",
            "【進化時】赤の自分のテイマーがいるとき、DP3000以下の相手のデジモン1体を消滅させる。",
            "【進化時】場上存在我方紅色馴獸師時，消滅對方1隻DP值3000以下的數碼寶貝。",
            "【进化时】当我方的场上存在红色驯兽师时，消灭对方1只DP不高于3000的数码宝贝。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                let opp = 1 - pctx.controller;
                let trash = pctx.game.trash_len(opp);
                trash >= 5
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTM",
        name: "Red Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &BASE, &RED_TAMER, &WEAK, &BIG, &FILLER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // With a red Tamer in play, digivolving into WarGrowlmon deletes a ≤3000 opponent Digimon.
    #[test]
    fn when_digivolving_with_red_tamer_deletes_weak() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["T-R4"]), inst(2, &["T-RTM"])];
        g.players[0].hand = vec!["BT2-017".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle = vec![inst(10, &["T-WEAK"]), inst(11, &["T-BIG"])];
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10) && !options.contains(&11));
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the weak one deleted"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTM",
        name: "Blue Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Regression: "a red Tamer in play" is the Tamer's CURRENT colour. A printed-blue
    // Tamer an effect made red (§2-2 gained colour, Q1728) IS a red Tamer — the delete fires.
    // (The printed read answered "blue" and deleted nothing.)
    #[test]
    fn when_digivolving_with_a_tamer_that_is_red_only_by_effect_deletes_weak() {
        let reg = Registry::new(vec![&CARD, &BASE, &BLUE_TAMER, &WEAK, &BIG, &FILLER]);
        let mut g = base_game();
        let mut tamer = inst(2, &["T-BTM"]);
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle = vec![inst(1, &["T-R4"]), tamer];
        g.players[0].hand = vec!["BT2-017".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle = vec![inst(10, &["T-WEAK"]), inst(11, &["T-BIG"])];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the Tamer is red NOW, so the ≤3000 delete fired"
        );
    }

    // Without a red Tamer, no delete is offered.
    #[test]
    fn no_delete_without_red_tamer() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["T-R4"])]; // no Tamer
        g.players[0].hand = vec!["BT2-017".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle = vec![inst(10, &["T-WEAK"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut picks = 0;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    picks += 1;
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(picks, 0, "no red Tamer ⇒ no delete prompt");
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }

    // Inherited [Your Turn]: opponent trash ≥ 5 → +1000 DP on the Digimon WarGrowlmon sits under.
    // DP 8000, off the printed card. It read 6000 while the promo face owned the base row.
    #[test]
    fn printed_dp_is_eight_thousand() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT2-017"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 8000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 8000);
    }

    #[test]
    fn inherited_plus_1000_when_opponent_trash_five() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT2-017", "T-BIG"])); // host top 5000
        g.players[1].trash = vec!["T-FILL".into(); 5];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000, "5000 + 1000");
    }
}
