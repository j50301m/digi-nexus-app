//! BT21-067 Garurumon（ガルルモン） — Purple Digimon, Lv.4, DP 4000, play cost 4, Champion, Vaccine,
//! [Beast]/[ADVENTURE].
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[Gabumon] in name or w/[ADVENTURE]
//!           trait: Cost 2
//!         [Security] At the end of the battle, play this card without paying the cost.
//!         [On Play] [When Digivolving] You may return 1 Digimon card with the [ADVENTURE] trait from
//!           your trash to the hand.
//! Inherited: [When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.
//! Security: (none)
//!
//! - digivolve lines: printed Purple Lv.3 cost 2 PLUS the `[Special Digivolution Condition]` two
//!   colour-agnostic OR-lines — "Lv.3 w/[Gabumon] in name" (`name: Some("ガブモン")`) and "Lv.3
//!   w/[ADVENTURE] trait" (`traits: &["アドベンチャー"]`), each cost 2.
//! - effect[0] `[Security]`: at the end of the §13-1-8-3 Security-Digimon battle, play this card free
//!   (`Op::PlayThisSecurityCardEndOfBattle`, the BT3-011 O3 idiom).
//! - effect[1]/[2] `[On Play]`+`[When Digivolving]` (one body): "you may return 1 [ADVENTURE] Digimon
//!   from your trash to the hand" — labeled yes/no gate (skipped when none), then the mandatory pick
//!   (`Op::MoveToHand`). The BT20-006 trash-return idiom.
//! - inherited `[When Attacking][OPT]` ＜Draw 1＞ + trash 1 = `common::draw_one_then_trash_one`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_067::RETURN_GATE;
use crate::decision::prompt::catalog::bt21_067::RETURN_PICK;

/// "Digimon card with the [ADVENTURE] trait".
fn adventure_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt21_067::TRAIT_EXACT_1.matches(&d)
}

fn return_adventure_from_trash(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let matching: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(adventure_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if matching.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((trash_idx, _)) = matching.get(pos).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![trash_idx],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-067",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Gabumon] in name: Cost 2 (any colour).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("ガブモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[ADVENTURE] trait: Cost 2 (any colour).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["アドベンチャー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.",
                "【アタック時】[ターンに1回]≪1ドロー≫し、自分の手札1枚を破棄する。",
                "【攻擊時】［每回合1次］《1抽》、並廢除我方手牌1張。",
                "【攻击时】[每回合1次]《抽1张卡》，并丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play-after-battle",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying the cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may return 1 Digimon card with the [ADVENTURE] trait from your trash to the hand.",
                "【登場時】【進化時】自分のトラッシュから、特徴に「アドベンチャー」を持つデジモンカード1枚を手札に戻せる。",
                "【登場時】【進化時】從我方廢卡區中，可將1張擁有「大冒險」特徵的數碼寶貝卡放回手牌。",
                "【登场时】【进化时】可以从我方的废弃区中，将1张拥有“大冒险”特征的数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle])),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_adventure_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_adventure_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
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

    static ADV_DGM: CardDef = CardDef {
        number: "T-ADV",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &ADV_DGM, &SMALL])
    }

    #[test]
    fn digivolve_lines() {
        assert_eq!(CARD.digivolve.len(), 3);
        assert_eq!(CARD.digivolve[1].name, Some("ガブモン"));
        assert_eq!(CARD.digivolve[2].traits, &["アドベンチャー"]);
    }

    // [On Play]: return an [ADVENTURE] Digimon from trash to hand.
    #[test]
    fn on_play_returns_adventure_from_trash() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT21-067".into()];
        g.players[0].trash = vec!["T-ADV".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ADV"),
            "[ADVENTURE] Digimon returned to hand"
        );
        assert!(c.players[0].trash.is_empty());
    }

    // [When Digivolving]: return an [ADVENTURE] Digimon from trash to hand (separate effect slot from
    // [On Play]'s identical body).
    #[test]
    fn when_digivolving_returns_adventure_from_trash() {
        static SRC3: CardDef = CardDef {
            number: "T-S3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &ADV_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].hand = vec!["BT21-067".into()];
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 digivolve draw
        g.players[0].trash = vec!["T-ADV".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ADV"),
            "[ADVENTURE] Digimon returned to hand on digivolve"
        );
    }

    // inherited [When Attacking][OPT]: ＜Draw 1＞ and trash 1 card in hand (shared body).
    #[test]
    fn inherited_when_attacking_draw_then_trash() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT21-067", "T-SM"])); // Garurumon buried under a carrier
        g.players[0].deck = vec!["T-SM".into()]; // draw fodder
        g.players[0].hand = vec!["T-ADV".into()]; // a hand card to trash
        g.players[1].security = vec!["T-SM".into()]; // keep the game undecided (§1-2)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ADV"),
            "the drawn/original hand card was trashed"
        );
    }

    // O3 [Security]: the Security Digimon fights first (deletes the ≤4000 attacker), then Garurumon is
    // played to the defender's field for free.
    #[test]
    fn security_battle_then_play() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SM"])); // attacker 3000 (≤4000)
        g.players[1].security = vec!["BT21-067".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "attacker lost the security battle"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-067")),
            "Garurumon played free"
        );
    }
}
