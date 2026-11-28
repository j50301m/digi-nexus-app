//! ST14-02 Impmon（インプモン） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Evil], Virus.
//! Digivolve: cost 0 from a Lv.2 Purple.
//! Effect: [When Attacking] If you have 20 or more cards in your trash, this Digimon may digivolve
//!         into [Beelzemon] from your trash for a digivolution cost of 3, ignoring its
//!         digivolution requirements.
//! Inherited: [Your Turn][Once Per Turn] When a card is trashed from your deck, delete 1 of your
//!            opponent's level 3 Digimon.
//! Security: (none)
//!
//! - Inherited (M1): a deck-trash on YOUR turn deletes one opponent Lv.3 Digimon (Once Per Turn).

use crate::card_query::catalog::st14_02 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st14_02::DELETE_OPP_LV3;
use crate::decision::prompt::catalog::st14_02::PICK_BEELZEMON;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.trash_len(ctx.controller) < 20 {
        return Ok(Outcome::Nothing);
    }
    // "may digivolve into [Beelzemon] from your trash" — optional pick over the Beelzemon-named
    // cards in the trash (0 = decline).
    let filter = CardFilter::any()
        .card_type(CardType::Digimon)
        .matches_name(&query::NAME_EXACT_BEELZEMON);
    let picks = ctx.pick_zone_cards_prompt(
        ctx.controller,
        CardZone::Trash,
        filter,
        0,
        1,
        &PICK_BEELZEMON,
    )?;
    let Some(&idx) = picks.first() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
        controller: ctx.controller,
        target: me,
        trash_index: idx,
        payment: Payment::Specified(3),
        requirements: crate::effect_evolution::catalog::st14_02::IGNORE_ALL.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

fn inherited_on_deck_trash(ctx: &Ctx) -> RunResult {
    // [Your Turn]: only on the controller's own turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &DELETE_OPP_LV3,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST14-02",
    name: "インプモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::EVIL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have 20 or more cards in your trash, this Digimon may digivolve into [Beelzemon] from your trash for a digivolution cost of 3, ignoring its digivolution requirements.",
                "【アタック時】自分のトラッシュが20枚以上のとき、このデジモンは自分のトラッシュの「ベルゼブモン」1枚に進化条件を無視して進化コスト3で進化できる。",
                "【攻擊時】我方廢卡區有20張卡片以上時，此數碼寶貝可無視進化條件耗費進化消耗值3進化為我方廢卡區中1張「墮天地獄獸」。",
                "【攻击时】当我方的废弃区中有20张或更多卡牌时，此数码宝贝可以无视进化条件支付3费用进化成我方废弃区中的1张“别西卜兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When a card is trashed from your deck, delete 1 of your opponent's level 3 Digimon.",
                "【自分のターン】[ターンに1回]自分のデッキが破棄されたとき、Lv.3の相手のデジモン1体を消滅させる。",
                "【我方回合】［每回合1次］我方卡組被廢除時，消滅對方1隻Lv.3的數碼寶貝。",
                "【我方的回合】[每回合1次]当我方的卡组被丢弃时，消灭对方1只Lv.3的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_deck_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A dummy "Beelzemon" the digivolve-from-trash can pick (name-contains match), no effects.
    static BEEL: CardDef = CardDef {
        number: "T-BEEL",
        name: "ベルゼブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static HOSTTOP: CardDef = CardDef {
        number: "T-HOSTTOP",
        name: "Hosttop",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_LV3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    // A synthetic emitter that fires `Op::EffectDigivolveFromTrash` at trash index 0 onto itself, with no
    // card-type pre-filter — to prove the op handler's own §8-1 Digimon gate rejects a non-Digimon.
    fn emit_bad_digivolve(ctx: &Ctx) -> RunResult {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::EffectDigivolveFromTrash {
                target: me,
                trash_index: 0,
                payment: Payment::WithoutPaying,
                controller: 0,
                requirements: RequirementMode::test_ignore_all(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
        ]))
    }
    static BADEMIT: CardDef = CardDef {
        number: "T-BADEMIT",
        name: "BadEmit",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| emit_bad_digivolve(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn mill_one(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashTopDeck {
                player: ctx.controller,
                n: 1,
            },
        ]))
    }
    static MILLER: CardDef = CardDef {
        number: "T-MILLER",
        name: "Miller",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mill_one(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_attacking_digivolves_beelzemon_from_trash() {
        let reg = Registry::new(vec![&CARD, &BEEL, &HOSTTOP, &OPP_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["ST14-02"])); // Impmon attacker
        // 19 filler + 1 Beelzemon = 20 in trash (meets the >=20 gate).
        let mut trash: Vec<String> = (0..19).map(|i| format!("J{i}")).collect();
        trash.push("T-BEEL".into());
        g.players[0].trash = (trash).into_iter().map(Into::into).collect();
        g.players[1].security = vec!["J99".into()]; // so attacking the player doesn't end it
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // Pick the Beelzemon (sole match in the trash → index 0 of the matching list).
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        let imp = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert_eq!(
            imp.stack(),
            vec!["ST14-02".to_string(), "T-BEEL".to_string()]
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "T-BEEL")); // left the trash
    }

    #[test]
    fn no_digivolve_under_20_trash() {
        let reg = Registry::new(vec![&CARD, &BEEL, &HOSTTOP, &OPP_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["ST14-02"]));
        g.players[0].trash = vec!["T-BEEL".into()]; // only 1 in trash → gate fails
        g.players[1].security = vec!["J99".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let imp = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert_eq!(imp.stack(), vec!["ST14-02".to_string()]); // no digivolve
    }

    #[test]
    fn inherited_deletes_opp_lv3_on_deck_trash() {
        let reg = Registry::new(vec![&CARD, &HOSTTOP, &OPP_LV3, &MILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        // Impmon as a digivolution source under a host (its inherited box is live).
        g.players[0]
            .battle
            .push(stack_of(1, &["ST14-02", "T-HOSTTOP"]));
        g.players[0].battle.push(stack_of(2, &["T-MILLER"])); // mills 1 on [Main]
        g.players[0].deck = vec!["J0".into()];
        g.players[1].battle.push(stack_of(20, &["T-OPP3"]));
        let mut e = Engine::new(g, &reg);
        // Activate the miller → trashes 1 from deck → M1 → Impmon inherited deletes the Lv.3.
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        assert!(e.committed().players[1].battle.iter().all(|i| i.iid != 20)); // deleted
    }

    #[test]
    fn digivolve_from_trash_rejects_non_digimon() {
        // The op's §8-1 gate: a non-Digimon (Option) in the trash must NOT be stacked as a
        // digivolution card. Revert the gate in `digivolve_from_trash` → this would stack T-OPT.
        let reg = Registry::new(vec![&CARD, &BADEMIT, &OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-BADEMIT"]));
        g.players[0].trash = vec!["T-OPT".into()]; // index 0 = an Option (not a Digimon)
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        let emitter = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        assert_eq!(emitter.stack(), vec!["T-BADEMIT".to_string()]); // nothing stacked on it
        assert!(c.players[0].trash.iter().any(|x| x == "T-OPT")); // the Option stays in the trash
    }
}
