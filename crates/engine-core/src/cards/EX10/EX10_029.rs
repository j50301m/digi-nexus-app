//! EX10-029 Warpmon（ワープモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / Sup./Appmon / System / [Transmission].
//! Digivolve: 黒 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   ＜Blocker＞
//! [Link DP] +3000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect]
//!   [When Linking] By trashing 1 of this Digimon's link cards, ＜De-Digivolve＞ effects don't affect
//!     1 of your Digimon until your opponent's turn ends.
//! [Inherited] (none)
//! Q&A:
//!   Q5084 — the [Link Effect] cost may be paid by trashing THIS card itself when it's the link card.
//!   Q5085 — with multiple link cards, the cost may be paid with ANOTHER of the host's link cards
//!     (owner picks → `Op::TrashLinks { picked: true }`).
//!
//! - "System" attribute has no §2-6 `Attribute` variant → `Attribute::Absent`, the word carried in `traits`; the "Sup./Appmon" form
//!   words fold into `traits` (BT23-022 idiom) alongside [Transmission]. `"Appmon"` in `traits` keeps
//!   it link / App-fusion eligible.
//! - printed ＜Blocker＞ = `Property::Blocker`.
//! - effect[0] `[Security]`: `Op::PlayThisSecurityCardEndOfBattle` (BT23-007 idiom).
//! - `[Link Effect] [When Linking]` = effect[1] `When::WhenLinking` + `ActiveAt::Link` (host is the
//!   just-linked `self_iid`, BT23-052 idiom): the §15-7 "by trashing 1 of this Digimon's link cards"
//!   cost, authored OPTIONAL (labeled yes/no) → `Op::TrashLinks { picked: true }` (Q5085) then grant 1
//!   of YOUR Digimon `Immunity::DeDigivolveByOpponentEffects` for `until_their_turn_end` — the
//!   opponent-effect-scoped ＜De-Digivolve＞ immunity (EX8-043/BT24-055 idiom; the printed text is "＜De-
//!   Digivolve＞ effects don't affect", which the opponent-source-scoped variant models faithfully — a
//!   ＜De-Digivolve＞ is always an opponent's effect against your Digimon).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_029::LINK_GATE;
use crate::decision::prompt::catalog::ex10_029::TARGET_PICK;

/// `[Link Effect] [When Linking]` (host = the just-linked `self_iid`): the §15-7 optional "by trashing
/// 1 of this Digimon's link cards" cost → 1 of your Digimon is immune to opponent ＜De-Digivolve＞ effects
/// until the opponent's turn ends.
static LINK_WHEN_LINKING_GRANT_IMMUNITY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&LINK_GATE),
    payment: CostPlan::One(CostPart::TrashLinks {
        host: CostPlacementHost::This,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let dur = until_their_turn_end(ctx);

        // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
        let cands = ctx.all_digimons(Filter::your_digimon());
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &TARGET_PICK)?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::GrantImmunity {
            targets: vec![target],
            immunity: Immunity::DeDigivolveByOpponentEffects,
            duration: dur,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX10-029",
    name: "ワープモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 2. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::TRANSMISSION],
    attribute: Attribute::System,
    form: Form::AppSuper,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying the cost.＜Blocker＞",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。≪ブロッカー≫",
                "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。\n《阻挡者》",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] By trashing 1 of this Digimon's link cards, ＜De-Digivolve＞ effects don't affect 1 of your Digimon until your opponent's turn ends.",
                "【リンク時】このデジモンのリンクカード1枚を破棄することで、相手のターン終了まで、自分のデジモン1体は≪退化≫の効果を受けない。",
                "【連線時】廢除1張此數碼寶貝的連線卡片，在對方回合結束前，我方1隻數碼寶貝不受《退化》的效果影響。",
                "【链接时】可丢弃此数码宝贝的1张链接卡牌，直到对方的回合结束为止，我方1只数码宝贝不受到《退化》效果的影响。",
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
        Effect::staged(
            When::WhenLinking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                stages: &LINK_WHEN_LINKING_GRANT_IMMUNITY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // A plain Appmon link card that can plug into any host (unconditional ＜Link＞).
    static LINK2: CardDef = CardDef {
        number: "T-LINK2",
        name: "Link2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.link_dp, 3000);
        assert!(
            CARD.link
                .as_ref()
                .is_some_and(|l| l.traits == ["アプモン"] && l.cost == 2)
        );
        assert!(test_base_traits(&CARD).any(|t| t == "アプモン"));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "includes the printed rainbow form route"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "single-colour line"
        );
    }

    // [Link Effect] [When Linking]: plugging Warpmon (the LINK card) into an [Appmon] HOST fires its
    // box on the HOST (`self_iid`): by trashing 1 of the host's link cards (Warpmon itself, the sole
    // one — Q5084), grant 1 of your Digimon the ＜De-Digivolve＞-by-opponent-effects immunity.
    #[test]
    fn when_linking_grants_dedigivolve_immunity() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-HOST"], &[])); // the HOST
        g.players[0].hand = vec!["EX10-029".into()]; // Warpmon is the LINK card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(
            host.links().is_empty(),
            "the just-linked card (Warpmon) was trashed as the cost (the sole link, Q5084)"
        );
        assert!(
            host.buffs().iter().any(|b| matches!(
                b.kind,
                BuffKind::Immune(Immunity::DeDigivolveByOpponentEffects)
            )),
            "granted the ＜De-Digivolve＞-by-opponent-effects immunity to a your Digimon (the host)"
        );
    }

    // REVERT-PROOF: declining the cost grants no immunity and keeps the link card.
    #[test]
    fn declining_the_cost_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST, &LINK2]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-HOST"], &[]));
        g.players[0].hand = vec!["EX10-029".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.links(),
            vec!["EX10-029".to_string()],
            "the link card (Warpmon) stayed"
        );
        assert!(
            !host
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(_))),
            "no immunity when the cost is declined"
        );
    }

    // [Security]: a checked Warpmon plays for free at the end of the battle.
    #[test]
    fn security_plays_at_end_of_battle() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-HOST"], &[])); // p1 attacker
        g.players[0].security = vec!["EX10-029".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-029")),
            "Warpmon played from security for free at the end of the battle"
        );
    }
}
