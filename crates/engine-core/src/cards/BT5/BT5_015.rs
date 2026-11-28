//! BT5-015 MetalGreymon: Alterous Mode（メタルグレイモン：アルタラウスモード） — digimon / red / Lv.5 / DP 8000 / play 8 / Ultimate / Vaccine / [Cyborg].
//! Digivolve: colors red; cost 3; level 4.
//! Digivolve: colors red; cost 1; level 5.
//! Effect: 【進化時】このデジモンの進化元に名称に「メタルグレイモン」を含むデジモンカードがあるとき、DP4000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【自分のターン】このデジモンが名称に「グレイモン」か「オメガモン」を含む間、このデジモンのDPを+2000する。
//! Security: (none)

use crate::card_query::catalog::bt5_015 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_015::DELETE_PICK;

fn has_metalgreymon_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_CONTAINS_METALGREYMON.matches(&d))
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_metalgreymon_under(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

fn name_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        d.matches_name(&query::PRINTED_1)
            || greymon_named(&d, &crate::card_query::catalog::bt5_015::NAME_CONTAINS_1)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT5-015",
    name: "メタルグレイモン：アルタラウスモード",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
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
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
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
            "[When Digivolving] If a Digimon card with [MetalGreymon] in its name is in this Digimon's digivolution cards, delete 1 of your opponent's Digimon with 4000 DP or less.",
            "【進化時】このデジモンの進化元に名称に「メタルグレイモン」を含むデジモンカードがあるとき、DP4000以下の相手のデジモン1体を消滅させる。",
            "【進化時】此數碼寶貝的進化元有名稱包含「機械暴龍獸」的數碼寶貝卡時，消滅對方1隻DP值4000以下的數碼寶貝。",
            "【进化时】当此数码宝贝的进化源中存在名称中包含“机械暴龙兽”的数码宝贝卡牌时，消灭对方1只DP不高于4000的数码宝贝。",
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
            condition: name_dp_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static METAL4: CardDef = CardDef {
        number: "T-MGREY",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREY4: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SMALL_FOE: CardDef = CardDef {
        number: "T-SFOE",
        name: "Smallfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG_FOE: CardDef = CardDef {
        number: "T-BFOE",
        name: "Bigfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn deletes_le4000_when_metalgreymon_underneath() {
        let reg = Registry::new(vec![&CARD, &METAL4, &SMALL_FOE, &BIG_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-MGREY"])); // a MetalGreymon to digivolve from
        g.players[0].hand = vec!["BT5-015".into()];
        g.players[0].deck = vec!["T-MGREY".into()];
        g.players[1].battle.push(inst(10, &["T-SFOE"])); // 4000 → eligible
        g.players[1].battle.push(inst(11, &["T-BFOE"])); // 5000 → out of range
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
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "≤4000 only"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "4000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "5000 foe survives"
        );
    }

    #[test]
    fn no_delete_without_metalgreymon_under() {
        let reg = Registry::new(vec![&CARD, &GREY4, &SMALL_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-GREY"])); // a plain Greymon (not MetalGreymon)
        g.players[0].hand = vec!["BT5-015".into()];
        g.players[0].deck = vec!["T-GREY".into()];
        g.players[1].battle.push(inst(10, &["T-SFOE"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let r = if r == StepResult::AwaitDecision {
            e.answer_choice(Answer::Number(0))
        } else {
            r
        };
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no MetalGreymon → no delete"
        );
    }

    // An 8000-DP Greymon-named top used to exercise BT5-015's inherited [Your Turn] +2000.
    // The inherited box only fires when BT5-015 is BURIED (a digivolution card), and it reads
    // the TOP Digimon's name — so the top must carry the qualifying "[Greymon]" name.
    static GREY_TOP: CardDef = CardDef {
        number: "T-GTOP",
        name: "ウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    #[test]
    fn inherited_dp_self_qualifies() {
        // BT5-015 buried under a top whose name holds 「グレイモン」: its inherited
        // [Your Turn] grants the top +2000.
        let reg = Registry::new(vec![&CARD, &GREY_TOP]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(inst(1, &["BT5-015", "T-GTOP"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 10000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            10000,
            "8000 + 2000 (top name has Greymon)"
        );
    }
}
