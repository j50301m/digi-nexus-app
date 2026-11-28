//! BT6-027 Majiramon（マジラモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Holy Dragon]/[Deva],
//! Data.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [When Digivolving] Trash 1 digivolution card from the top of 1 of your opponent's
//!         Digimon.
//! Inherited: [When Attacking][Once Per Turn] If your opponent has no Digimon with digivolution
//!            cards in play, unsuspend this Digimon.
//! Security: (none)
//!
//! References: Q1418.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_027::TRASH_TOP_PROMPT;

/// True when the controller's OPPONENT has ≥1 battle-area Digimon WITH digivolution cards (the
/// `Ctx` mirror of BT6-020/024's persistent check).
fn opponent_has_digimon_with_digivolution(ctx: &Ctx) -> bool {
    let opp = 1 - ctx.controller;
    ctx.game.battle(opp).any(|inst| {
        inst.digivolution_len() >= 1
            && top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
    })
}

fn when_digivolving_trash_top(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_TOP_PROMPT)?;
    Ok(Outcome::Sequence(
        target
            .into_iter()
            .map(|iid| Op::TrashTopDigivolution { iid, count: 1 })
            .collect(),
    ))
}

fn inherited_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if opponent_has_digimon_with_digivolution(ctx) {
        return Ok(Outcome::Nothing); // "If your opponent has NO Digimon with digivolution cards"
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-027",
    name: "マジラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::HOLY_DRAGON, crate::TypeTrait::DEVA],
    effect_texts: &[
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
                "[When Digivolving] Trash 1 digivolution card from the top of 1 of your opponent's Digimon.",
                "【進化時】相手のデジモン1体の進化元を、上から1枚破棄する。",
                "【進化時】從最上面廢除對方1隻數碼寶貝的進化元卡1張。",
                "【进化时】丢弃对方1只数码宝贝最上方的1张进化源。",
            ),
        },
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
                "[When Attacking][Once Per Turn] If your opponent has no Digimon with digivolution cards in play, unsuspend this Digimon.",
                "【アタック時】［ターンに1回］進化元を持つ相手のデジモンがいないとき、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］場上不存在對方持有進化元的數碼寶貝時，此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]当对方场上不存在持有进化源的数码宝贝时，将此数码宝贝转换为活跃状态。",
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
                run: |ctx| when_digivolving_trash_top(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "Oundmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VICT: CardDef = CardDef {
        number: "T-VICT",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn digivolving_trashes_opponent_top_digivolution() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].battle.push(stack_of(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT6-027".into()];
        // opponent Digimon with stack [bottom OUND, top OPP-under, active OPP]: trash the TOP under.
        g.players[1]
            .battle
            .push(stack_of(10, &["T-OUND", "T-OPP", "T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        // The [When Digivolving] trash-top pick prompts even with one legal target;
        // answer it with the only opponent Digimon (iid 10).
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("survives");
        // TrashTopDigivolution removes the card directly below the active top; the bottom OUND stays.
        assert_eq!(opp.stack().len(), 2);
        assert_eq!(
            opp.stack_bottom().map(String::as_str),
            Some("T-OUND"),
            "bottom kept"
        );
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OPP"),
            "active top kept"
        );
    }

    #[test]
    fn inherited_unsuspends_when_opponent_has_none_with_digivolution() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OPP_UNDER, &VICT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Attacker (T-TOP over Majiramon); opponent has only a BARE Digimon ⇒ condition met.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-027", "T-TOP"], false));
        g.players[1].battle.push(stack_of(10, &["T-VICT"], true)); // bare suspended target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let atk = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert!(
            !atk.suspended,
            "unsuspended (opponent had none with digivolution cards)"
        );
    }

    #[test]
    fn inherited_no_unsuspend_when_opponent_has_digivolution() {
        let reg = Registry::new(vec![&CARD, &TOP, &OPP, &OPP_UNDER, &VICT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-027", "T-TOP"], false));
        // opponent Digimon WITH digivolution cards ⇒ condition fails; plus a bare suspended target.
        g.players[1]
            .battle
            .push(stack_of(10, &["T-OUND", "T-OPP"], false));
        g.players[1].battle.push(stack_of(11, &["T-VICT"], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(11),
            }),
            StepResult::Idle
        );
        let atk = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert!(
            atk.suspended,
            "stays suspended (opponent has a Digimon with digivolution cards)"
        );
    }
}
