//! BT5-031 MetalGarurumon（メタルガルルモン） — Blue Digimon, Lv.6, DP 11000, play cost 11, Mega, [Cyborg], Data.
//! Digivolve: Blue Lv.5: Cost 3.
//! Effect: [When Digivolving] If a Digimon card with [Garurumon] is in this Digimon's digivolution
//!         cards, return 1 of your opponent's Digimon with an [On Deletion] effect to the bottom of
//!         its owner's deck. Trash all of the digivolution cards of that Digimon.
//! Inherited: [When Attacking][Once Per Turn] Gain 1 memory.
//! Security: (none)
//!
//! References: §4-15-2, §4-7-8.

use crate::card_query::catalog::bt5_031 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_031::PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Gate: one of THIS instance's digivolution cards (stack below the top) has [Garurumon] in name.
    let has_garurumon_under = ctx.game.instance(&self_iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_CONTAINS_GARURUMON.matches(&d))
    });
    if !has_garurumon_under {
        return Ok(Outcome::Nothing);
    }
    // Target opponent Digimon WITH an [On Deletion] effect (top printed OR under-card inherited,
    // §4-15-2). The AND-only Filter can't express it, so build the iid list with the helper.
    let candidates: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| has_on_deletion_in_stack(ctx.game, ctx.registry, iid.clone()))
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(candidates, 1, 1, &PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}

fn inherited_attack_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-031",
    name: "メタルガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] Gain 1 memory.",
                "【アタック時】［ターンに1回］メモリーを+1する。",
                "【攻擊時】［每回合1次］記憶體+1。",
                "【攻击时】[每回合1次]内存值+1。",
            ),
        },
        EffectText {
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
                "[When Digivolving] If a Digimon card with [Garurumon] is in this Digimon's digivolution cards, return 1 of your opponent's Digimon with an [On Deletion] effect to the bottom of its owner's deck. Trash all of the digivolution cards of that Digimon.",
                "【進化時】このデジモンの進化元に名称に「ガルルモン」を含むデジモンカードがあるとき、【消滅時】効果を持つ相手のデジモン1体をデッキの下に戻す。そのデジモンの持つ進化元は破棄する。",
                "【進化時】此數碼寶貝的進化元有名稱包含「加魯魯獸」的數碼寶貝卡時，將對方1隻持有【消滅時】效果的數碼寶貝放回卡組下面。廢除該數碼寶貝所持有的進化元。",
                "【进化时】当此数码宝贝的进化源中存在名称中包含“加鲁鲁兽”的数码宝贝卡牌时，将对方1只拥有【消灭时】效果的数码宝贝放回到其卡组最下方。丢弃该数码宝贝所有的进化源。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GARURUMON: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static NON_GARU: CardDef = CardDef {
        number: "T-NG",
        name: "WolfMon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Digimon WITH an [On Deletion] effect (a deletable target).
    static OPP_OND: CardDef = CardDef {
        number: "T-OND",
        name: "OnDelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    // An opponent Digimon WITHOUT any [On Deletion] effect (NOT a target).
    static OPP_PLAIN: CardDef = CardDef {
        number: "T-OPLN",
        name: "PlainOpp",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-OU",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] over a [Garurumon] base → return an opponent Digimon WITH [On Deletion] to
    // the deck bottom; its digivolution card is trashed. The plain opponent is NOT a candidate.
    #[test]
    fn returns_opponent_with_on_deletion_when_garurumon_under() {
        let reg = Registry::new(vec![&CARD, &GARURUMON, &OPP_OND, &OPP_PLAIN, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack(1, &["T-GARU"])); // Garurumon base (the digivolve source)
        g.players[0].hand = vec!["BT5-031".into()];
        g.players[0].deck = vec!["T-UND".into()]; // §8-1-3 draw-1 has a card
        g.players[1].battle.push(stack(5, &["T-OU", "T-OND"])); // [On Deletion] target over 1 under-card
        g.players[1].battle.push(stack(6, &["T-OPLN"])); // no [On Deletion] → not a candidate
        g.players[1].deck = vec![];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // The pick offers ONLY the [On Deletion] opponent (iid 5). `pick_from_iids` surfaces as a
        // `ChooseDigimon` decision over the caller-built option set.
        if let StepResult::AwaitDecision = r
            && let DecisionKind::ChooseDigimon { options, .. } = &e.decision().expect("pick").kind
        {
            assert!(
                options.contains(&5) && !options.contains(&6),
                "only the [On Deletion] opponent is offered"
            );
        }
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![5]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "the [On Deletion] opponent left the field"
        );
        assert_eq!(
            c.players[1].deck.first().map(|s| s.as_str()),
            Some("T-OND"),
            "top → deck bottom"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OU"),
            "its digivolution card was trashed"
        );
    }

    // No [Garurumon] under → the whole [When Digivolving] is skipped (nothing returned).
    #[test]
    fn no_effect_without_garurumon_under() {
        let reg = Registry::new(vec![&CARD, &NON_GARU, &OPP_OND, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack(1, &["T-NG"])); // non-Garurumon base
        g.players[0].hand = vec!["BT5-031".into()];
        g.players[0].deck = vec!["T-UND".into()];
        g.players[1].battle.push(stack(5, &["T-OND"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 5),
            "opponent untouched"
        );
    }

    // Inherited [When Attacking][Once Per Turn]: gain 1 memory when the carrier attacks.
    #[test]
    fn inherited_gains_memory_on_attack() {
        let reg = Registry::new(vec![&CARD, &GARURUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        // A top Digimon over BT5-031 (so BT5-031's inherited [When Attacking] is live).
        g.players[0].battle.push(stack(1, &["BT5-031", "T-GARU"]));
        g.players[1].security = vec!["T-GARU".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            1,
            "the inherited [When Attacking] gained 1 memory"
        );
    }
}
