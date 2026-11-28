//! EX12-072 Metal Empire（メタルエンパイア） — Option / Black / use cost 2 / [ME].
//! Number: EX12-072 · Name: Metal Empire · Card Type: Option · Colour: Black · Cost: 2 ·
//!   Traits: [ME].
//! [Effect]
//!   ＜Use Req. ([ME] trait)＞ (Specified cards let you ignore color requirements.)
//!   {Security} [All Turns] All of your [ME] trait Digimon gain ＜Guard＞. (When any of your other
//!     Digimon would leave the battle area by your opponent's effects, by deleting this Digimon,
//!     they don't leave.)
//!   [Main] Add your bottom security card to the hand and place this card face up as the bottom
//!     security card.
//! [Security]
//!   [Security] You may play 1 level 5 or lower [ME] trait Digimon card from your hand without
//!     paying the cost.
//! Q&A: Q6887, Q6888-6890, Q6891.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_072::PLAY_GATE;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::ex12_072::TRAIT_EXACT_1.matches(card)
}

/// The `{Security}[All Turns]` aura recipients: the owner's [ME]-trait field Digimon.
fn your_me_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::ex12_072::TRAIT_EXACT_1.matches(&d)
}

/// `[Main]`: add the bottom security card to the hand, then place this card face up at the
/// security bottom (the EX9-072 cycle; Q6887: an empty stack skips only the add).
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

/// `[Security]`: you may play 1 level-≤5 [ME]-trait Digimon card from your hand for free.
fn security_play_me(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_level().matches(|l| l <= 5)
                && crate::card_query::catalog::ex12_072::TRAIT_EXACT_1.matches(&d)
        },
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX12-072",
    name: "メタルエンパイア",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::ME],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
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
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 level 5 or lower [ME] trait Digimon card from your hand without paying the cost.",
                "【セキュリティ】自分の手札から、特徴「ME」を持つLv.5以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【安全區】從我方手牌中，1張擁有「ME」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌中，不支付费用登场1张拥有“ME”特征且等级不高于Lv.5的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_cycle(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_me(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Security,
        scope: Scope::YourMatching(your_me_digimon),
        turn: TurnScope::Always,
        // A keyword GRANT reading only static board state — the `DpAndKeyword` contract.
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Guard)],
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

    static ME_DIGI: CardDef = CardDef {
        number: "T-ME72",
        name: "T-ME72",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::ME],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN72",
        name: "T-PLAIN72",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] deletes p0's battle iid 1 (an opponent effect from p0's view).
    static OPP_DELETER: CardDef = CardDef {
        number: "T-OPPDEL72",
        name: "T-OPPDEL72",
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

    #[test]
    fn faceup_security_aura_grants_guard_and_the_responder_fires() {
        let reg = Registry::new(vec![&CARD, &ME_DIGI, &PLAIN, &OPP_DELETER]);
        let mut g = game();
        g.turn = 1;
        g.players[0].security = vec![SecCard::up("EX12-072".into())];
        g.players[0].battle.push(inst(1, &["T-PLAIN72"]));
        g.players[0].battle.push(inst(2, &["T-ME72"]));
        g.players[1].battle.push(inst(10, &["T-OPPDEL72"]));
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Guard),
            "the face-up {{Security}} aura grants the [ME] Digimon ＜Guard＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Guard),
            "a non-[ME] Digimon gains nothing"
        );
        // The opponent's effect deletes iid 1 → the GRANTED ＜Guard＞ offers the sacrifice.
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 10 }),
            StepResult::AwaitDecision,
            "the granted ＜Guard＞ opens the sacrifice offer"
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the protected Digimon stayed"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the ＜Guard＞ holder was deleted as the cost"
        );
    }

    #[test]
    fn facedown_copy_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &ME_DIGI]);
        let mut g = game();
        g.players[0].security = vec![SecCard::down("EX12-072".into())];
        g.players[0].battle.push(inst(2, &["T-ME72"]));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Guard),
            "§15-14-5: a face-DOWN {{Security}} persistent is dormant (Q6891 shuffle reset)"
        );
    }

    // Box coverage: [Security] (effect[1]) — checked as a security card, may play 1
    // level-≤5 [ME] trait Digimon card from hand free.
    #[test]
    fn security_plays_lv5_or_lower_me_digimon_free() {
        let reg = Registry::new(vec![&CARD, &ME_DIGI, &PLAIN]);
        let mut g = game();
        g.turn = 1;
        g.memory = -10; // p0-axis: memory sits on the TURN PLAYER p1's side (§16-16)
        g.players[0].hand = vec!["T-ME72".into()];
        g.players[0].security = vec!["EX12-072".into()];
        g.players[1].battle.push(inst(1, &["T-PLAIN72"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ME72")),
            "the [ME] Digimon was played from hand free"
        );
        assert!(c.players[0].hand.is_empty());
    }

    #[test]
    fn main_cycles_bottom_security_and_self_places_faceup_bottom() {
        let reg = Registry::new(vec![&CARD, &ME_DIGI]);
        let mut g = game();
        // The [ME] field Digimon satisfies BOTH §4-22 (black) and the ＜Use Req.＞ waiver.
        g.players[0].battle.push(inst(1, &["T-ME72"]));
        g.players[0].hand = vec!["EX12-072".into()];
        g.players[0].security = vec![
            SecCard::down("T-ME72".into()), // bottom (index 0) — the one added to hand
            SecCard::down("T-ME72".into()),
        ];
        g.memory = 3;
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
            bottom.card, "EX12-072",
            "this card became the bottom security card"
        );
        assert!(
            bottom.faceup,
            "placed FACE UP (the {{Security}} aura goes live)"
        );
    }
}
