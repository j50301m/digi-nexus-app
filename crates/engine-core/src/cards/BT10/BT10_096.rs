//! BT10-096 Burning Star Crusher（バーニングスタークラッシャー） — Red Option, play cost 4.
//! Effect:
//!   [Main] Choose 1 of your level 4 or higher Digimon with [Shoutmon] in its name. Delete 1 of your
//!     opponent's Digimon with DP less than or equal to the chosen Digimon.
//! Security:
//!   [Security] Reveal the top 3 cards of your deck. You may add 1 Digimon card with [Xros Heart] in
//!     its traits among them to your hand AND play 1 [Taiki Kudo] among them without paying its memory
//!     cost. Place the rest at the bottom of your deck in any order.
//!
//! - effect[0] `[Main]`: pick a friendly Lv≥4 [Shoutmon]-name Digimon (the comparator); delete 1
//!   opponent Digimon whose EFFECTIVE DP ≤ the chosen Digimon's effective DP (read live; the
//!   comparator is on the field, so no post-play gap). No comparator → the whole effect is skipped.
//!
//! - effect[1] `[Security]`: reveal top 3; the add-1-[Xros Heart]-Digimon and play-1-[Taiki Kudo]-free
//!   clauses are BOTH-OR-NEITHER (Q2029), so a single labeled gate covers the whole "you may", then
//!   each present clause is performed (Q2028 — Taiki can be played even with no Xros-Heart card, and
//!   vice versa). Q2027: Taiki is played directly from the public batch. The joint role choice
//!   keeps its add and play distinct; addition, actual play, and return occur in that order.

use crate::card_query::catalog::bt10_096 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt10_096::GROUP_XROS_HEART_ADD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt10_096::GROUP_TAIKI_PLAY;

use crate::decision::prompt::catalog::bt10_096::COMPARATOR_PROMPT;
use crate::decision::prompt::catalog::bt10_096::DELETE_PROMPT;

use crate::decision::prompt::catalog::bt10_096::SEC_ADD_PICK;
use crate::decision::prompt::catalog::bt10_096::SEC_PLAY_PICK;

fn main_effect(ctx: &Ctx) -> RunResult {
    // Pick the comparator (a friendly Lv≥4 [Shoutmon]); none → the effect does nothing.
    let comparators = ctx
        .all_digimons(Filter::your_digimon().min_level(4))
        .into_iter()
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i)
                .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_SHOUTMON))
        })
        .collect::<Vec<_>>();
    if comparators.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(chosen) = ctx
        .pick_from_iids_prompt(comparators, 1, 1, &COMPARATOR_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let cap = ctx.game.dp(ctx.registry, &chosen);
    // "Delete 1 of your opponent's Digimon with DP ≤ the chosen Digimon" (effective DP, A2).
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(cap),
        false,
        &DELETE_PROMPT,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

fn security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let add = revealed_offsets_where(&reveal, |d| {
                d.is_digimon_card() && d.matches_trait(&query::TRAIT_EXACT_XROS_HEART)
            });
            let play = revealed_offsets_where(&reveal, |d| d.matches_name(&query::NAME_EXACT_3));
            let mut ops = Vec::new();
            {
                let roles = ctx.for_play_role(
                    ctx.controller,
                    CardZone::Deck,
                    1,
                    ctx.pick_optional_roles_from_revealed_prompt(
                        &reveal,
                        vec![
                            RevealRoleSpec {
                                label: SEC_ADD_PICK.clone(),
                                groups: vec![RevealGroup {
                                    label: GroupLabel::Text(GROUP_XROS_HEART_ADD.clone()),
                                    eligible: add,
                                    min: 1,
                                    max: 1,
                                }],
                            },
                            RevealRoleSpec {
                                label: SEC_PLAY_PICK.clone(),
                                groups: vec![RevealGroup {
                                    label: GroupLabel::Text(GROUP_TAIKI_PLAY.clone()),
                                    eligible: play,
                                    min: 1,
                                    max: 1,
                                }],
                            },
                        ],
                        &REVEAL_ROLES_WINDOW,
                    ),
                )?;
                if let Some(offset) = roles.first().and_then(|r| r.first()).copied() {
                    ops.push(Op::AddRevealedToHand {
                        batch: batch.clone(),
                        offsets: vec![offset],
                    });
                }
                if let Some(offset) = roles.get(1).and_then(|r| r.first()).copied() {
                    ops.push(Op::PlayRevealedCard {
                        batch: batch.clone(),
                        offset,
                        trigger_on_play: true,
                        enters_suspended: false,
                    });
                }
            }
            ops.push(Op::ReturnRevealed {
                batch,
                to_top_offsets: Vec::new(),
            });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-096",
    name: "バーニングスタークラッシャー",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Choose 1 of your level 4 or higher Digimon with [Shoutmon] in its name. Delete 1 of your opponent's Digimon with DP less than or equal to the chosen Digimon.",
                "【メイン】名称に「シャウトモン」を含むLv.4以上の自分のデジモン1体を選ぶ。そのデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【主要】選擇我方1隻名稱包含「咆哮獸」Lv.4以上的數碼寶貝。消滅對方1隻DP值低於該數碼寶貝的數碼寶貝。",
                "【主要】选择我方1只Lv.4或更高等级且名称中包含“高吼兽”的数码宝贝。消灭对方1只DP不高于该数码宝贝DP的数码宝贝。",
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
                "[Security] Reveal the top 3 cards of your deck. You may add 1 Digimon card with [Xros Heart] in its traits among them to your hand and play 1 [Taiki Kudo] among them without paying its memory cost. Place the rest at the bottom of your deck in any order.",
                "【セキュリティ】自分のデッキの上から3枚オープンする。その中の特徴に「クロスハート」を持つデジモンカード1枚を手札に加え、「工藤タイキ」1枚をコストを支払わずに登場できる。残りは好きな順番でデッキの下に戻す。",
                "【安全區】從我方卡組最上面翻開3張卡片。將其中1張擁有「Xros Heart」特徵的數碼寶貝卡加入手牌、1張「工藤大樹」不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。",
                "【安防】翻开我方卡组最上方的3张卡牌。将其中1张拥有“Xros Heart”特征的数码宝贝卡牌加入手牌，可以不支付费用登场1张“工藤大器”。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHOUT5: CardDef = CardDef {
        number: "T-SHOUT5",
        name: "シャウトモンX5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OPPS",
        name: "Oppsmall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OPPB",
        name: "Oppbig",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn main_deletes_le_chosen_dp() {
        let reg = Registry::new(vec![&CARD, &SHOUT5, &OPP_SMALL, &OPP_BIG]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "T-SHOUT5")); // comparator 11000 DP
        g.players[1].battle.push(on_field(10, "T-OPPS")); // 5000 ≤ 11000 → deletable
        g.players[1].battle.push(on_field(11, "T-OPPB")); // 15000 > 11000 → not deletable
        g.players[0].hand = vec!["BT10-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "deleted the 5000 DP one"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 15000 DP one survives"
        );
    }

    #[test]
    fn security_plays_taiki_and_adds_xros_heart() {
        // Reveal 3 = Taiki(top), Shoutmon(Xros Heart), filler. Add Shoutmon, play Taiki free.
        static TAIKI: CardDef = CardDef {
            number: "BT10-087",
            name: "工藤タイキ",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::GENERAL, crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        static XH_DIGI: CardDef = CardDef {
            number: "T-XHD",
            name: "シャウトモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        static FILLER: CardDef = CardDef {
            number: "T-FILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAIKI, &XH_DIGI, &FILLER, &OPP_SMALL]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-OPPS")); // p1 attacker
        // tail = top: revealed top 3 = TAIKI(o0), XHD(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-XHD".into(), "BT10-087".into()];
        g.players[0].security = vec!["BT10-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    let add = options.iter().position(|c| c == "T-XHD").unwrap();
                    let play = options.iter().position(|c| c == "BT10-087").unwrap();
                    e.answer_choice(Answer::RoleIndices(vec![vec![add], vec![play]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Play half: Taiki Kudo entered as a Tamer (free).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT10-087")),
            "Taiki Kudo played from the reveal for free"
        );
        // B3 add-to-hand half: the [Xros Heart] Digimon (Shoutmon) went to the hand, NOT deck bottom.
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-XHD"),
            "the [Xros Heart] Digimon was added to hand (B3)"
        );
        assert!(
            !c.players[0].deck.iter().any(|x| x == "T-XHD"),
            "the added card left the deck"
        );
        // The filler routed to the deck bottom (index 0), not the hand / trash.
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "filler → deck bottom"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "filler NOT added to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "filler NOT trashed"
        );
    }
}
