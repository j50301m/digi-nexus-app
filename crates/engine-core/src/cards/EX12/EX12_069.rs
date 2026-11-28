//! EX12-069 Virus Busters（ウィルスバスターズ） — Option / Yellow / use cost 2 / [VB].
//! [Effect]
//!   ＜Use Req. ([VB] trait)＞ (Specified cards let you ignore color requirements.)
//!   {Security} [Your Turn] When one of your level 4 or higher [VB] trait Digimon attacks, you
//!     may play 1 [VB] trait Digimon card of the same level from your hand with the cost reduced
//!     by 3.
//!   [Main] Add your bottom security card to the hand and place this card face up as the bottom
//!     security card.
//! [Security]
//!   [Security] You may play 1 level 5 or lower [VB] trait Digimon card from your hand without
//!     paying the cost.
//! Q&A: Q6876, Q6877-6880, Q6881, Q6882.

use crate::card_query::catalog::ex12_069 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_069::ATTACK_GATE;
use crate::decision::prompt::catalog::ex12_069::ATTACK_PICK;
use crate::decision::prompt::catalog::ex12_069::PLAY_GATE;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::ex12_069::PRINTED_1.matches(card)
}

/// `{Security}[Your Turn]` (NEW-7 face-up-security sweep): your lv≥4 [VB] Digimon attacks →
/// you may play 1 same-level [VB] Digimon card from hand at cost −3.
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking {
        facts: Some(ref facts),
        ..
    } = ctx.event.clone()
    else {
        return false;
    };
    facts.owner == ctx.controller
        && facts.is_digimon
        && facts.matches_trait(&query::PRINTED_1)
        && facts.level().matches(|level| level >= 4)
}

fn faceup_attack_play_same_level(ctx: &ActivationCtx) -> RunResult {
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Q6882: "of the same level" reads the attacker's CURRENT top level at processing time.
    let lvl = top_card_def(ctx.game, ctx.registry, attacker)
        .map_or(CardNumber::ABSENT, |d| d.effective_level());
    if !lvl.exists() {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_level().equal_to(lvl)
                    && crate::card_query::catalog::ex12_069::PRINTED_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&ATTACK_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pick) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &ATTACK_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::PrintedCost { discount: 3 },
            player: ctx.controller,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Main]`: add the bottom security card to the hand, then place this card face up at the
/// security bottom (Q6876: an empty stack skips only the add).
fn main_cycle(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.security_len(ctx.controller) > 0 {
        ops.push(Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Security,
            indices: vec![0], // index 0 = the bottom of the stack (`Vec` tail = top)
        });
    }
    ops.push(Op::PlaceThisCardFaceUpOnSecurityBottom);
    Ok(Outcome::Sequence(ops))
}

/// `[Security]`: you may play 1 level-≤5 [VB]-trait Digimon card from your hand for free.
fn security_play_vb(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_level().matches(|l| l <= 5)
                && crate::card_query::catalog::ex12_069::PRINTED_1.matches(&d)
        },
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX12-069",
    name: "ウィルスバスターズ",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::VB],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Add your bottom security card to the hand and place this card face up as the bottom security card.",
                "【メイン】自分のセキュリティを下から1枚手札に加え、このカードをセキュリティの下に表向きで置く。",
                "【主要】從我方安全區最下面將1張卡片加入手牌、將這張卡片正面朝上放置在安全區下面。",
                "【主要】将我方安防区最下方的1张卡牌加入手牌，并将此卡牌正面朝上置于安防区的最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 level 5 or lower [VB] trait Digimon card from your hand without paying the cost.",
                "【セキュリティ】自分の手札から、特徴「VB」を持つLv.5以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【安全區】從我方手牌中，1張擁有「VB」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌中，不支付费用登场1张拥有“VB”特征且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Security} [Your Turn]",
                "{セキュリティ}【自分のターン】",
                "｛安全區｝【我方回合】",
                "{安防}【我方的回合】",
            )),
            text: PromptText::new(
                "{Security} [Your Turn] When one of your level 4 or higher [VB] trait Digimon attacks, you may play 1 [VB] trait Digimon card of the same level from your hand with the cost reduced by 3.",
                "{セキュリティ}【自分のターン】特徴「VB」を持つLv.4以上の自分のデジモンがアタックしたとき、自分の手札から、そのデジモンと同じLv.の特徴「VB」を持つデジモンカード1枚を支払うコスト-3で登場できる。",
                "｛安全區｝【我方回合】我方擁有「VB」特徵Lv.4以上的數碼寶貝攻擊時，從我方手牌中，該數碼寶貝和1張相同Lv.擁有「VB」特徵的數碼寶貝卡耗費消耗值-3即可登場。",
                "{安防}【我方的回合】当我方拥有“VB”特征且Lv.4或更高等级的数码宝贝进行攻击时，可以从我方的手牌中，以需支付的费用-3登场1张与该数码宝贝Lv.数值相同且拥有“VB”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        // {Security}[Your Turn]: the NEW-7 face-up-security attack trigger.
        Effect::new(
            When::WhenYouAttack,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                run: |ctx| faceup_attack_play_same_level(ctx),
            },
        ),
        // On-use [Main] (Hand): the bottom-security cycle.
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_cycle(ctx),
        }),
        // [Security]: free play of 1 lv≤5 [VB] Digimon from hand.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_vb(ctx),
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

    // A lv.5 [VB] Yellow attacker (also the §4-22 / ＜Use Req.＞ source).
    static VB5A: CardDef = CardDef {
        number: "T-VB5A69",
        name: "T-VB5A69",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    // The same-level (lv.5) [VB] hand card, play cost 5 (→ 2 after the -3).
    static VB5B: CardDef = CardDef {
        number: "T-VB5B69",
        name: "T-VB5B69",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    // A lv.4 [VB] hand card — NOT the same level, must be excluded from the pick.
    static VB4: CardDef = CardDef {
        number: "T-VB469",
        name: "T-VB469",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    static VAN: CardDef = CardDef {
        number: "T-VAN69",
        name: "T-VAN69",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // {Security}[Your Turn]: a face-up copy + a lv.5 [VB] attack → play the SAME-LEVEL hand
    // card at cost −3 (the lv.4 [VB] is excluded from the candidates).
    #[test]
    fn faceup_attack_plays_same_level_at_minus_three() {
        let reg = Registry::new(vec![&CARD, &VB5A, &VB5B, &VB4, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(2, &["T-VB5A69"]));
        g.players[0].security = vec![SecCard::up("EX12-069".into())];
        g.players[0].hand = vec!["T-VB5B69".into(), "T-VB469".into()];
        g.players[1].security = vec!["T-VAN69".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VB5B69")),
            "the same-level [VB] card was played"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VB469"),
            "the lv.4 (different level) card stayed in hand"
        );
        assert_eq!(crate::memory_from(c, 0), 10 - 2, "play cost 5 − 3 = 2 paid");
    }

    // [Main]: bottom security to hand + this card face up at the security bottom (the [VB]
    // yellow field Digimon satisfies BOTH §4-22 and the ＜Use Req.＞ waiver).
    #[test]
    fn main_cycles_bottom_security_and_places_faceup_bottom() {
        let reg = Registry::new(vec![&CARD, &VB5A, &VAN]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-VB5A69"]));
        g.players[0].hand = vec!["EX12-069".into()];
        g.players[0].security = vec![
            SecCard::down("T-VAN69".into()), // bottom (index 0) — the one added to hand
            SecCard::down("T-VAN69".into()),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the bottom security card was added to the hand"
        );
        assert_eq!(c.players[0].security.len(), 2);
        let bottom = &c.players[0].security[0];
        assert_eq!(
            bottom.card, "EX12-069",
            "this card became the bottom security card"
        );
        assert!(bottom.faceup, "placed FACE UP (Q6877 — it stays revealed)");
        assert_eq!(crate::memory_from(c, 0), 10 - 2, "paid the use cost 2");
    }

    // [Security]: checked on the opponent's attack → free play of a lv≤5 [VB] Digimon from
    // hand (the lv.6 candidate is excluded).
    #[test]
    fn security_plays_le5_vb_free() {
        static VB6: CardDef = CardDef {
            number: "T-VB669",
            name: "T-VB669",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            traits: &[crate::TypeTrait::VB],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VB5B, &VB6, &VAN]);
        let mut g = game();
        g.turn = 1; // the opponent's turn — p1 attacks p0
        g.memory = 0;
        g.players[1].battle.push(inst(1, &["T-VAN69"]));
        g.players[0].security = vec!["EX12-069".into()];
        g.players[0].hand = vec!["T-VB5B69".into(), "T-VB669".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "resume loop exhausted");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VB5B69")),
            "the lv≤5 [VB] card was played from hand for free"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VB669"),
            "the lv.6 card was excluded and stayed in hand"
        );
        assert_eq!(crate::memory_from(c, 0), 0, "free — no memory paid");
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX12-069"),
            "the checked Option went to the trash (§13-1-8-4)"
        );
    }
}
