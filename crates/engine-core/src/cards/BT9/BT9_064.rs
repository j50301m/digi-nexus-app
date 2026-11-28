//! BT9-064 Grademon（グレイドモン） — Black Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Warrior]/[X-Antibody],
//! Vaccine.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with [Alphamon] in its
//!         name among them to your hand, and place 1 card with [X Antibody] in its traits among them
//!         under this Digimon as its bottom digivolution card. Trash the rest.
//! Inherited: [End of Attack] If this Digimon has [Alphamon] in its name, delete 1 of your opponent's
//!            Digimon with a play cost of 5 or less.
//! Security: (none)

use crate::card_query::catalog::bt9_064 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_064::GROUP_ALPHAMON_NAME;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt9_064::GROUP_X_ANTIBODY_UNDER;

use crate::decision::prompt::catalog::bt9_064::DELETE_PICK;
use crate::decision::prompt::catalog::bt9_064::NAME_PICK;
use crate::decision::prompt::catalog::bt9_064::XAB_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        move |ctx, batch| route_revealed(ctx, batch, host),
    ))
}

fn route_revealed(ctx: &Ctx, batch: RevealBatch, host: Iid) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    // Revealed in display order (offset 0 = top of deck).
    let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
        revealed_offsets_where(&reveal, pred)
    };
    // ONE window: group A [Alphamon]-name → HAND, group B [X-Antibody] trait → UNDER
    // — "two distinct cards" is the window's unconditional cross-role exclusion.
    let name_offsets = offsets_where(&|d| d.matches_name(&query::PRINTED_1));
    let xab_offsets =
        offsets_where(&|d| crate::card_query::catalog::bt9_064::TRAIT_EXACT_1.matches(&d));
    let sets = ctx.pick_roles_from_revealed_prompt(
        &reveal,
        vec![
            RevealRoleSpec {
                label: NAME_PICK.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_ALPHAMON_NAME.clone()),
                    eligible: name_offsets,
                    min: 1,
                    max: 1,
                }],
            },
            RevealRoleSpec {
                label: XAB_PICK.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_X_ANTIBODY_UNDER.clone()),
                    eligible: xab_offsets,
                    min: 1,
                    max: 1,
                }],
            },
        ],
        &REVEAL_ROLES_WINDOW,
    )?;
    let name_chosen: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
    let xab_chosen: Vec<DeckOffset> = sets.get(1).cloned().unwrap_or_default();

    Ok(Outcome::Sequence(vec![
        Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: name_chosen,
        },
        Op::PlaceRevealedUnder {
            batch: batch.clone(),
            offsets: xab_chosen,
            host,
            below_top: false,
        },
        Op::TrashRevealed { batch },
    ]))
}

fn end_of_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let has_alphamon =
        top_card_def(ctx.game, ctx.registry, me).is_some_and(|d| d.matches_name(&query::PRINTED_1));
    if !has_alphamon {
        return Ok(Outcome::Nothing);
    }
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(5),
        false,
        &DELETE_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT9-064",
    name: "グレイドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WARRIOR, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] If this Digimon has [Alphamon] in its name, delete 1 of your opponent's Digimon with a play cost of 5 or less.",
                "【アタック終了時】このデジモンが名称に「アルファモン」を含むとき、登場コスト5以下の相手のデジモン1体を消滅させる。",
                "【攻擊結束時】此數碼寶貝名稱包含「阿爾法獸」時，消滅對方1隻登場消耗值5以下的數碼寶貝。",
                "【攻击结束时】当此数码宝贝的名称中包含“阿尔法兽”时，消灭对方1只登场费用不高于5的数码宝贝。",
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
                "[When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with [Alphamon] in its name among them to your hand, and place 1 card with [X Antibody] in its traits among them under this Digimon as its bottom digivolution card. Trash the rest.",
                "【進化時】自分のデッキの上から3枚オープンする。その中の名称に「アルファモン」を含むカード1枚を手札に加え、特徴に「X抗体」を持つカード1枚をこのデジモンの進化元の下に置く。残りは破棄する。",
                "【進化時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「阿爾法獸」的卡片加入手牌，將1張擁有「X抗體」特徵的卡片放置在此數碼寶貝的進化元下面。廢除其餘卡片。",
                "【进化时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“阿尔法兽”的卡牌加入手牌，1张拥有“X抗体”特征的卡牌置于此数码宝贝的进化源最下方。剩余的卡牌丢弃。",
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
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An [Alphamon]-name card (group A → hand).
    static ALPHA: CardDef = CardDef {
        number: "T-ALPHA",
        name: "アルファモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // An [X-Antibody]-trait card (group B → under).
    static XAB: CardDef = CardDef {
        number: "T-XAB",
        name: "Xabmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A plain filler (→ trashed).
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // An opponent Digimon with play cost 5 (deletable).
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An inert security Option: no [Security] effect, no battle — the check just trashes it, so the
    // attack doesn't win outright (§1-2 would end the game before [End of Attack] fires).
    static SEC_INERT: CardDef = CardDef {
        number: "T-SEC064",
        name: "T-SEC064",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    // effect[1] inherited [End of Attack]: the carrier's top is named [Alphamon] → delete a ≤5-cost
    // opponent Digimon at the end of the attack (BT9-062 sibling box).
    #[test]
    fn end_of_attack_alphamon_carrier_deletes_le5() {
        let reg = Registry::new(vec![&CARD, &ALPHA, &OPP5, &SEC_INERT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        // BT9-064 buried under an [Alphamon] top so the inherited box's name gate reads the carrier's
        // Alphamon top.
        g.players[0].battle.push(inst(1, &["BT9-064", "T-ALPHA"]));
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
        g.players[1].security = vec!["T-SEC064".into()]; // keep the game undecided
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            r = e.answer_choice(Answer::Iids(vec![10]));
            guard += 1;
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤5-cost opponent Digimon was deleted at end of attack (Alphamon carrier)"
        );
    }

    // [When Digivolving]: reveal top3 = Alphamon(o0), XAB(o1), FILL(o2). Add Alphamon to hand, place
    // XAB under this Digimon as bottom dv-card, trash FILL.
    #[test]
    fn reveal_routes_alphamon_hand_xab_under_rest_trash() {
        let reg = Registry::new(vec![&CARD, &SRC, &ALPHA, &XAB, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT9-064".into()];
        // The §8-1-3 digivolve draw takes the very top card first; put a throwaway "T-DRAW" on top so
        // the [When Digivolving] reveal still sees T-ALPHA(o0), T-XAB(o1), T-FILL(o2). Deck tail = top.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-XAB".into(),
            "T-ALPHA".into(),
            "T-FILL".into(), // drawn by §8-1-3 (consumed before the reveal)
        ];
        let mut e = Engine::new(g, &reg);
        // Digivolve Grademon onto the source (hand idx 0).
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // ONE window: Alphamon (option 0) → hand, XAB (option 1) → under.
        assert_eq!(r, StepResult::AwaitDecision, "the merged roles window");
        let r = e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]]));
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.events().iter().any(|event| matches!(event,
            ClientEvent::Moved { to: Zone::Trash, cards, .. }
                if cards.iter().flatten().any(|card| card == XAB.number))),
            "selected under-card never visits trash"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ALPHA".to_string()),
            "Alphamon added to hand"
        );
        // The XAB card is now a digivolution card under iid 1 (bottom = stack[0]).
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack_bottom(),
            Some(&"T-XAB".to_string()),
            "XAB placed under as bottom dv-card"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the rest (FILL) was trashed"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-XAB".to_string()),
            "XAB left the trash (now under)"
        );
    }
}
