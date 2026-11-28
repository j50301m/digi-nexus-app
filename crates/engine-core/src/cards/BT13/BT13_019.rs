//! BT13-019 Gankoomon（ガンクゥモン） — Digimon / Red,Black / Lv.6 / DP 13000 / play 13 /
//!   digivolve Red,Black 5 from Lv.5
//! Traits: Holy Warrior / Royal Knight · Form Mega · Attribute Data
//! [Effect]
//!   ＜Blocker＞
//!   [On Play][When Digivolving] Without paying the cost, you may play 1 Digimon card with
//!     [Sistermon] in its name from your trash or 1 Digimon card with the [Royal Knight] trait
//!     from the digivolution cards of your Digimon in the breeding area. This effect can't play
//!     [Omnimon] or [Gankoomon].
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q2277.

use crate::card_query::catalog::bt13_019 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_019::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_019::PLAY_PICK;

/// "[Royal Knight] trait, but NOT named [Omnimon]/[Gankoomon]" — the breeding-under candidate
/// (Q2277: X-Antibody names like "Omnimon X Antibody" differ from "オメガモン", so they ARE eligible).
fn rk_not_excluded(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && crate::card_query::catalog::bt13_019::TRAIT_EXACT_1.matches(&d)
        && !query::NAME_EXACT_OMNIMON.matches(&d)
        && !query::NAME_EXACT_GANKOOMON.matches(&d)
}

/// "[Sistermon] in its name" Digimon card (trash candidate). Omnimon/Gankoomon are not Sistermon
/// names, so the exclusion never bites here, but keep it explicit per the printed clause.
fn sistermon_trash(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && query::NAME_CONTAINS_3.matches(&d)
        && !query::NAME_EXACT_OMNIMON.matches(&d)
        && !query::NAME_EXACT_GANKOOMON.matches(&d)
}

fn play_sistermon_or_rk(ctx: &ActivationCtx) -> RunResult {
    let me = ctx.controller;
    let mut srcs: Vec<SelectionSource> = Vec::new();
    let mut cards: Vec<CardId> = Vec::new();
    // (a) [Sistermon]-name Digimon cards in the trash.
    for (i, c) in ctx.game.trash(me).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(sistermon_trash) {
            srcs.push(SelectionSource::Trash(i));
            cards.push(c.clone());
        }
    }
    // (b) [Royal Knight]-trait under-cards of your breeding-area Digimon (excluding the top form).
    for inst in ctx.game.breeding(ctx.controller) {
        for (pos, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if rk_not_excluded(d) {
                srcs.push(SelectionSource::Under {
                    host: inst.iid(),
                    position: pos,
                });
                cards.push(source_id.to_string());
            }
        }
    }
    if cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.choose_card_sources_prompt(&srcs, (1, 1), &PLAY_PICK),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let op = match selected {
            SelectedSource::Trash(index) => Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: me,
                zone: Zone::Trash,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
            SelectedSource::Under(card) => Op::PlayUnderCardAsDigimon {
                card,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            },

            _ => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-019",
    name: "ガンクゥモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Without paying the cost, you may play 1 Digimon card with [Sistermon] in its name from your trash or 1 Digimon card with the [Royal Knight] trait from the digivolution cards of your Digimon in the breeding area. This effect can't play [Omnimon] or [Gankoomon].",
            "【登場時】【進化時】自分のトラッシュから、名称に「シスタモン」を含むデジモンカード1枚か、育成エリアの自分のデジモンの進化元から、特徴に「ロイヤルナイツ」を持つデジモンカード1枚を、コストを支払わずに登場できる。この効果で「オメガモン」と「ガンクゥモン」は登場できない。",
            "【登場時】【進化時】從我方廢卡區中，1張名稱包含「修女獸」的數碼寶貝卡、或從我方育成區數碼寶貝的進化元中，1張擁有「皇家騎士」特徵的數碼寶貝卡不需耗費消耗值即可登場。「奧米加獸」和「頑固獸」無法以此效果登場。",
            "【登场时】【进化时】可以不支付费用，从我方废弃区中登场1张名称中包含“修女兽”的数码宝贝卡牌或从我方养成区中数码宝贝的进化源中登场1张拥有“皇家骑士”特征的数码宝贝卡牌。无法通过此效果登场“奥米加兽”和“顽固兽”。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_sistermon_or_rk(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_sistermon_or_rk(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SISTERMON: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ブラン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RK_UNDER: CardDef = CardDef {
        number: "T-RK",
        name: "エグザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        form: Form::InTraining,
        ..CardDef::EMPTY
    };
    static HOST5: CardDef = CardDef {
        number: "T-H5",
        name: "Host5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [On Play]: play a [Sistermon] Digimon card from the trash for free.
    #[test]
    fn plays_sistermon_from_trash() {
        let reg = Registry::new(vec![&CARD, &SISTERMON, &HOST5]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-019".into()];
        g.players[0].trash = vec!["T-SIS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SIS")),
            "the Sistermon was played from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-SIS"),
            "left the trash"
        );
    }

    // [On Play]: play a [Royal Knight] from a BREEDING Digimon's under-cards (A1 breeding host).
    #[test]
    fn plays_rk_from_breeding_under_cards() {
        let reg = Registry::new(vec![&CARD, &RK_UNDER, &HOST5, &EGG]);
        let mut g = game();
        g.players[0].hand = vec!["BT13-019".into()];
        // A breeding Digimon (Host5mon) with an RK (Examon) sitting underneath it.
        g.players[0].breeding.push(inst(5, &["T-RK", "T-H5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RK")),
            "the RK was played from the breeding Digimon's under-cards into the battle area"
        );
        // The breeding host kept only its top form (the under RK left).
        let host = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 5)
            .expect("breeding host");
        assert_eq!(
            host.stack(),
            vec!["T-H5".to_string()],
            "the RK under-card was removed"
        );
    }

    // [When Digivolving] (box #1, not [On Play]'s #0): digivolving via the printed Red+Black
    // line also fires the shared handler.
    #[test]
    fn when_digivolving_plays_sistermon_from_trash() {
        static SRC5RB: CardDef = CardDef {
            number: "T-SRC5RB",
            name: "T-SRC5RB",
            card_type: CardType::Digimon,
            colors: &[Color::Red, Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5RB, &SISTERMON]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SRC5RB"]));
        g.players[0].hand = vec!["BT13-019".into()];
        g.players[0].trash = vec!["T-SIS".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SIS")),
            "the Sistermon was played from the trash"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("BT13-019"));
    }

    // ＜Blocker＞ is printed.
    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT13-019"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }
}
