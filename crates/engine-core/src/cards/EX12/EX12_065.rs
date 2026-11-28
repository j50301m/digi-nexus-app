//! EX12-065 Kaguyamon（カグヤモン） — Digimon / Purple·Green / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Puppet]/[Sanmyojin]/[Tentei Hachibushu]/[Shambala]/[TB].
//! Digivolve (standard): Purple·Green Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Puppet]/[Shambala] trait: Cost 3
//! [Effect]
//!   ＜Fortitude＞
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 play cost 5 or
//!     lower [Puppet] or [Shambala] trait card from your trash without paying the cost.
//!   [All Turns] All of your [Puppet] or [TB] trait Digimon gain ＜Blocker＞ and ＜Retaliation＞.
//!   [On Deletion] Return 1 of your opponent's lowest level Digimon to the bottom of the deck.
//! [Inherited] / [Security] (none)
//!
//! Q&A references: Q6866.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_065::BOTTOM_PICK;
use crate::decision::prompt::catalog::ex12_065::PLAY_GATE;

/// A play-cost ≤5 [Puppet]/[Shambala]-trait PLAYABLE card (Digimon or Tamer).
fn puppet_or_shambala_le5(d: LiveCard<'_>) -> bool {
    matches!(d.printed_card_type(), CardType::Digimon | CardType::Tamer)
        && d.is_play_cost_at_most(5)
        && (crate::card_query::catalog::ex12_065::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_065::TRAIT_EXACT_2.matches(&d))
}

/// The `[All Turns]` aura recipients: the controller's [Puppet]-or-[TB]-trait field Digimon.
fn your_puppet_or_tb_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (crate::card_query::catalog::ex12_065::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex12_065::TRAIT_EXACT_3.matches(&d))
}

/// box1 (`[On Play][When Digivolving][When Attacking][OPT]`): may play 1 matching ≤5 card from
/// the trash free.
fn trash_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], puppet_or_shambala_le5, &PLAY_GATE)
}

/// box3 `[On Deletion]` (mandatory): return 1 opponent LOWEST-level Digimon to the deck bottom.
fn on_deletion_bottom_lowest(ctx: &Ctx) -> RunResult {
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    // Ruling 57 invariant A (§2-9-2 / Q2807 / Q3796): a LEVEL-LESS Digimon has no level, so it
    // neither sets nor ties the extreme, and with no levelled Digimon there is no lowest at all.
    // The old `i32::MAX` sentinel was right only while a levelled rival existed — with none, every
    // candidate tied at the sentinel and ALL of them read as "lowest".
    let min = CardNumber::lowest(ids.iter().map(|i| ctx.level(i)));
    if !min.exists() {
        return Ok(Outcome::Nothing);
    }
    let tied: Vec<Iid> = ids.into_iter().filter(|i| ctx.level(i) == min).collect();
    let target = match tied.as_slice() {
        [only] => Some(only.clone()),
        _ => ctx
            .pick_from_iids_prompt(tied, 1, 1, &BOTTOM_PICK)?
            .into_iter()
            .next(),
    };
    Ok(match target {
        Some(iid) => Outcome::Sequence(vec![Op::ReturnToDeckBottom { iid, top: false }]),
        None => Outcome::Nothing,
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX12-065",
    name: "カグヤモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        crate::TypeTrait::PUPPET,
        crate::TypeTrait::SANMYOJIN,
        crate::TypeTrait::TENTEI_HACHIBUSHU,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::TB,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Puppet]/[Shambala] trait: Cost 3 (one line
        // per trait alternative).
        DigivolveReq {
            traits: &["パペット型"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Fortitude],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 play cost 5 or lower [Puppet] or [Shambala] trait card from your trash without paying the cost.",
                "【登場時】【進化時】【アタック時】[ターン1回]自分のトラッシュから、特徴「パペット型」/「シャンバラ」を持つ登場コスト5以下のカード1枚をコストを支払わず登場できる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］從我方廢卡區中，1張擁有「玩偶型」/「香巴拉」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以从我方的废弃区中，不支付费用登场1张拥有“玩偶型”/“香巴拉”特征且登场费用不高于5的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Return 1 of your opponent's lowest level Digimon to the bottom of the deck.",
                "【消滅時】最もLv.の低い相手のデジモン1体をデッキの下に戻す。",
                "【消滅時】將對方1隻Lv.最低的數碼寶貝放回卡組下面。",
                "【消灭时】将对方1只Lv.数值最低的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| trash_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_bottom_lowest(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(your_puppet_or_tb_digimon),
        turn: TurnScope::Always,
        // A keyword GRANT reading only static board state — the `DpAndKeyword` contract.
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Blocker),
                Modifier::Keyword(Property::Retaliation),
            ],
        },
    }],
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
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    // A cost-4 [Puppet] Lv.4 — the trash-play target.
    static PUP4: CardDef = CardDef {
        number: "T-PUP465",
        name: "T-PUP465",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A cost-7 [Puppet] — over the ≤5 cap, never a candidate.
    static PUP7: CardDef = CardDef {
        number: "T-PUP765",
        name: "T-PUP765",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A [TB]-only Digimon — an aura recipient without [Puppet].
    static TB3: CardDef = CardDef {
        number: "T-TB365",
        name: "T-TB365",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TB],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN65",
        name: "T-PLAIN65",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV5OPP: CardDef = CardDef {
        number: "T-LV565",
        name: "T-LV565",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] deletes p0's battle iid 1.
    static OPP_DELETER: CardDef = CardDef {
        number: "T-OPPDEL65",
        name: "T-OPPDEL65",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &PUP4,
            &PUP7,
            &TB3,
            &PLAIN,
            &LV5OPP,
            &OPP_DELETER,
        ])
    }

    #[test]
    fn on_play_plays_a_le5_trait_card_from_trash_free() {
        let reg = registry();
        let mut g = game();
        g.memory = 13;
        g.players[0].hand = vec!["EX12-065".into()];
        // Only PUP4 fits the ≤5 cap; PUP7 and the trait-less PLAIN are never offered.
        g.players[0].trash = vec!["T-PUP465".into(), "T-PUP765".into(), "T-PLAIN65".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision, "the trash-play gate pauses");
        r = e.answer_choice(Answer::Indices(vec![0])); // the sole candidate (PUP4)
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-PUP465")),
            "the ≤5 [Puppet] was played from the trash free"
        );
        assert_eq!(c.memory, 13 - 12, "only the hard play cost 12 was paid");
        assert_eq!(
            c.players[0].trash.len(),
            2,
            "the over-cap / trait-less cards stayed"
        );
    }

    #[test]
    fn aura_grants_blocker_and_retaliation_to_puppet_or_tb_only() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-065"]));
        g.players[0].battle.push(inst(2, &["T-TB365"]));
        g.players[0].battle.push(inst(3, &["T-PLAIN65"]));
        g.players[1].battle.push(inst(10, &["T-TB365"]));
        for iid in [1, 2] {
            assert!(
                crate::has_keyword(&g, &reg, iid, Property::Blocker),
                "{iid} ([Puppet]/[TB], incl. self) gains ＜Blocker＞"
            );
            assert!(
                crate::has_keyword(&g, &reg, iid, Property::Retaliation),
                "{iid} ([Puppet]/[TB], incl. self) gains ＜Retaliation＞"
            );
        }
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Blocker),
            "a trait-less Digimon gets nothing"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 10, Property::Retaliation),
            "the OPPONENT's [TB] Digimon gets nothing (YourMatching)"
        );
    }

    // [On Deletion]: the LOWEST-level opponent Digimon (unique minimum → no tie pick) goes to
    // the deck bottom (deck front).
    #[test]
    fn on_deletion_returns_lowest_level_opponent_to_deck_bottom() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.players[0].battle.push(inst(1, &["EX12-065"]));
        g.players[1].battle.push(inst(10, &["T-PLAIN65"])); // Lv.3 — the unique lowest
        g.players[1].battle.push(inst(11, &["T-LV565"])); // Lv.5
        g.players[1].battle.push(inst(12, &["T-OPPDEL65"]));
        g.players[1].deck = vec!["T-LV565".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 12 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 10, "unexpected decision loop");
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-level Digimon left the battle area"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-PLAIN65"),
            "it reached the BOTTOM of the deck (Vec front)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the higher-level Digimon stayed"
        );
        assert_eq!(CARD.digivolve.len(), 4, "two colour + two trait SDC lines");
        assert!(CARD.properties.contains(&Property::Fortitude));
    }
}
