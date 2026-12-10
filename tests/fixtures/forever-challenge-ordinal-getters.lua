A_Admin.SetGuildChallenges({
    {challengeType=5,current=4,max=7,gold=25,maxGold=200},
    {challengeType=2,current=9,max=0,gold=98,maxGold=99},
    {challengeType=0,current=0,max=7,gold=0,maxGold=123},
    {challengeType=1,current=1,max=-1,gold=88,maxGold=99},
})
assert(GetNumGuildChallenges()==2, 'only slots with positive max count')
local function assert_row(n, expectedID, expectedCurrent, expectedMax, expectedGold, expectedMaxGold)
    local id,current,max,gold,maxGold = GetGuildChallengeInfo(n)
    assert(id==expectedID and current==expectedCurrent and max==expectedMax and gold==expectedGold and maxGold==expectedMaxGold)
end
assert_row(1,0,0,7,0,123)
assert_row(2,5,4,7,25,200)
assert(select('#',GetGuildChallengeInfo(0))==0)
assert(select('#',GetGuildChallengeInfo(3))==0)
assert(select('#',GetGuildChallengeInfo(-1))==0)
A_Admin.SetGuildChallenges({{challengeType=4,current=2,max=4,gold=10,maxGold=40},{challengeType=0,current=1,max=0,gold=2,maxGold=3}})
assert(GetNumGuildChallenges()==1)
assert_row(1,4,2,4,10,40)
assert(select('#',GetGuildChallengeInfo(2))==0)
A_Admin.SetGuildChallenges()
assert(GetNumGuildChallenges()==0 and select('#',GetGuildChallengeInfo(1))==0)
