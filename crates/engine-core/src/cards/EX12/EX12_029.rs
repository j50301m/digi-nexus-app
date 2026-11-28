//! EX12-029 Sagomon（サゴモン） — Digimon / Blue·Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Wizard]/[Shambala]/[SW].
//! Digivolve (standard): Blue·Yellow Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Shambala] trait: Cost 3
//! [Special Play Condition] DigiXros -2: 1 Lv.5 or lower Digimon card w/[Gokuumon] in text or
//!   w/[SW] trait
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon or Tamers can't suspend until
//!     their turn ends. Then, 1 of your other [SW] trait Digimon may gain ＜Alliance＞ for the
//!     turn and attack.
//! [Inherited Effect]
//!   [When Attacking] [Once Per Turn] Trash the bottom 2 digivolution cards of 1 of your
//!     opponent's Digimon. Then, 1 of their Digimon with no digivolution cards can't suspend
//!     until their turn ends.
//! [Security] (none)
//!
//! References: Q6760, Q6761, Q6762, §15-1-3, §15-8-3-7.

use crate::cards::prelude::*;

// The DigiXros slot as the four faces print it; the fields alone cannot state the OR.
use crate::decision::prompt::catalog::ex12_029::LOCK_PICK;
use crate::decision::prompt::catalog::ex12_029::SUSPEND_LOCK_PICK;
use crate::decision::prompt::catalog::ex12_029::TRASH_TARGET_PICK;
use crate::decision::prompt::catalog::ex12_029::XROS_HEADING;

/// The DigiXros material: a Lv.≤5 DIGIMON card with [Gokuumon] in its text OR the [SW] trait
/// (the EX12-015/056 slot, NEW-10 `is`).
fn gokuumon_text_or_sw_le5(d: &LiveCard<'_>) -> bool {
    d.is_level_at_most(5)
        && (crate::card_query::catalog::ex12_029::TEXT_GOKUUMON.matches(d)
            || crate::card_query::catalog::ex12_029::TRAIT_EXACT_1.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: 1 opponent Digimon-or-Tamer can't suspend until their turn
/// ends, then the shared "1 of your other [SW] trait Digimon may gain ＜Alliance＞ … and attack".
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // "Digimon or Tamers" — Filter is Digimon-only, so build the pool by hand.
    let pool: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    let mut ops = Vec::new();
    if !pool.is_empty()
        && let Some(target) = ctx
            .pick_from_iids_prompt(pool, 1, 1, &SUSPEND_LOCK_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Restrict {
            iid: target,
            restriction: Restriction::Suspend,
            duration: until_their_turn_end(ctx),
        });
    }
    let me = ctx.self_iid.clone();
    if ops.is_empty() {
        other_sw_alliance_then_attack(
            ctx,
            me,
            &crate::card_query::catalog::ex12_029::TRAIT_EXACT_1,
        )
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            other_sw_alliance_then_attack(
                ctx,
                me,
                &crate::card_query::catalog::ex12_029::TRAIT_EXACT_1,
            )
        }))
    }
}

/// Inherited `[When Attacking][Once Per Turn]`: trash the bottom 2 digivolution cards of 1
/// opponent Digimon; then 1 of their NO-digivolution-card Digimon can't suspend until their
/// turn ends (the counts read on the post-trash board — the EX12-026 idiom).
fn inherited_trash_bottom_then_lock(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_TARGET_PICK)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashBottomDigivolution {
            iid: target,
            count: Declared::Fixed(2),
        }],
        |ctx, _applied| then_lock_a_bare_one(ctx),
    ))
}

/// "Then, 1 of their Digimon with no digivolution cards can't suspend until the end of their turn."
/// — the counts are read on the board AFTER the trash (§15-8-3-7): a target the trash really
/// emptied qualifies, one whose trash was blocked keeps its cards and does not.
fn then_lock_a_bare_one(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_from_iids_prompt(cands, 1, 1, &LOCK_PICK)?.first() {
            Some(pick) => Outcome::Sequence(vec![Op::Restrict {
                iid: pick.clone(),
                restriction: Restriction::Suspend,
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX12-029",
    name: "サゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[
        crate::TypeTrait::WIZARD,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // SDC: Lv.4 w/[Shambala] trait (no colour gate).
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    digixros: &[XrosReq {
        materials: &[XrosMaterialSpec {
            card_type: Some(CardType::Digimon),
            is: Some(gokuumon_text_or_sw_le5),
            heading: Some(&XROS_HEADING),
            ..XrosMaterialSpec::EMPTY
        }],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your opponent's Digimon or Tamers can't suspend until their turn ends. Then, 1 of your other [SW] trait Digimon may gain ＜Alliance＞ for the turn and attack.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。その後、ターン終了まで、特徴「SW」を持つ他の自分のデジモン1体は≪連携≫を得て、そのデジモンでアタックできる。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。之後，在回合結束前，我方1隻其他擁有「SW」特徵的數碼寶貝獲得《聯手》、可以使用該數碼寶貝進行攻擊。",
                "【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。此后，直到回合结束为止，我方另1只拥有“SW”特征的数码宝贝可以获得《联协》效果，并用该数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon. Then, 1 of their Digimon with no digivolution cards can't suspend until their turn ends.",
                "【アタック時】[ターン1回]相手のデジモン1体の進化元を下から2枚破棄する。その後、相手のターン終了まで、進化元を持たない相手のデジモン1体はレストできない。",
                "【攻擊時】［每回合1次］從下面廢除對方1隻數碼寶貝的進化元卡2張。之後，在對方回合結束前，對方1隻未持有進化元的數碼寶貝無法休息。",
                "【攻击时】[每回合1次]丢弃对方1只数码宝贝最下方的2张进化源。此后，直到对方的回合结束为止，对方1只没有进化源的数码宝贝无法转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_trash_bottom_then_lock(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    static TAMER: CardDef = CardDef {
        number: "T-TAMER29",
        name: "T-TAMER29",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static L3: CardDef = CardDef {
        number: "T-L329",
        name: "T-L329",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L429",
        name: "T-L429",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HOST6: CardDef = CardDef {
        number: "T-HOST29",
        name: "T-HOST29",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC29",
        name: "T-SEC29",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BASE4: CardDef = CardDef {
        number: "T-BASE29",
        name: "T-BASE29",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn has_suspend_lock(i: &Instance) -> bool {
        i.buffs().iter().any(|b| {
            matches!(b.kind, BuffKind::Restrict(Restriction::Suspend))
                && matches!(b.duration, crate::DurationData::UntilNextTurn)
        })
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-029");
        assert_eq!(CARD.colors, &[Color::Blue, Color::Yellow]);
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "2 standard lines + the [Shambala] SDC"
        );
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    #[test]
    fn xros_material_accepts_non_sw_gokuumon_text_and_rejects_lv6() {
        static OLD_GOKUU: CardDef = CardDef {
            number: "BT12-039",
            name: "ゴクウモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::BEASTKIN],
            ..CardDef::EMPTY
        };
        static SW6: CardDef = CardDef {
            number: "T-SW629",
            name: "T-SW629",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            traits: &[crate::TypeTrait::SW],
            ..CardDef::EMPTY
        };
        assert!(
            gokuumon_text_or_sw_le5(&LiveCard::loose(&OLD_GOKUU)),
            "text member without [SW]"
        );
        assert!(
            !gokuumon_text_or_sw_le5(&LiveCard::loose(&SW6)),
            "Lv.6 fails the Lv.≤5 cap"
        );
    }

    // [On Play]: a TAMER is a legal "can't suspend" target (the hand-built Digimon∪Tamer pool);
    // with no other [SW] Digimon the alliance step is silently skipped.
    #[test]
    fn on_play_locks_suspend_on_a_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &L4]);
        let mut g = game();
        g.players[0].hand = vec!["EX12-029".into()];
        g.players[1].battle.push(inst(10, &["T-TAMER29"]));
        g.players[1].battle.push(inst(11, &["T-L429"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 5 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10])); // the Tamer
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("tamer");
        assert!(
            has_suspend_lock(tamer),
            "the Tamer got the can't-suspend restriction until their turn ends"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.buffs().is_empty()),
            "the bystander Digimon untouched"
        );
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card locks a Tamer's suspend.
    #[test]
    fn when_digivolving_locks_suspend_on_a_tamer() {
        let reg = Registry::new(vec![&CARD, &BASE4, &TAMER, &L4]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-BASE29"])); // Blue Lv.4 — matches the digivolve req
        g.players[0].hand = vec!["EX12-029".into()];
        g.players[1].battle.push(inst(10, &["T-TAMER29"]));
        g.players[1].battle.push(inst(11, &["T-L429"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 5 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10])); // the Tamer
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("tamer");
        assert!(
            has_suspend_lock(tamer),
            "the Tamer got the can't-suspend restriction until their turn ends"
        );
    }

    // Inherited chain: bottom-2 trash, then the "no digivolution cards" pick reads the
    // actual post-trash counts — the just-emptied target qualifies, the 1-dv bystander does not.
    #[test]
    fn inherited_trashes_bottom_two_then_locks_a_bare_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST6, &L3, &L4, &SEC]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-029", "T-HOST29"]));
        g.players[1]
            .battle
            .push(inst(10, &["T-L329", "T-L329", "T-L429"])); // 2 dv cards → 0 after
        g.players[1].battle.push(inst(11, &["T-L329", "T-L429"])); // 1 dv card, untouched
        g.players[1].security = vec![SecCard::down("T-SEC29".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            // Both pauses accept iid 10: the trash-target pick, then the lock pick whose only
            // candidate is iid 10 (iid 11 still has 1 > 0 digivolution cards).
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let hit = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target");
        assert_eq!(
            hit.stack(),
            vec!["T-L429".to_string()],
            "bottom 2 digivolution cards trashed"
        );
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-L329").count(),
            2,
            "both landed in the owner's trash"
        );
        assert!(has_suspend_lock(hit), "the now-bare Digimon can't suspend");
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.buffs().is_empty()),
            "the 1-dv bystander was never lockable"
        );
    }
}
