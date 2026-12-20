-- Retail and Forever ImageSharingConstantsDocumentation.lua.
local uploadStatuses = {
    Disabled = 0,
    Failed = 1,
    Success = 2,
    Locked = 3,
    ListPagesApiCallFailed = 4,
    ListPagesBadRequest = 5,
    ListPagesUnauthorized = 6,
    ListPagesForbidden = 7,
    ListPagesNotFound = 8,
    ListPagesTooManyRequests = 9,
    ListPagesGenericFailure = 10,
    ListPagesEmptyBoardID = 11,
    ListPagesInvalidBookmark = 12,
    CreatePageApiCallFailed = 13,
    CreatePageBadRequest = 14,
    CreatePageUnauthorized = 15,
    CreatePageForbidden = 16,
    CreatePageNotFound = 17,
    CreatePageTooManyRequests = 18,
    CreatePageGenericFailure = 19,
    CreatePageNoBoardIDFound = 20,
    CreatePostApiCallFailed = 21,
    CreatePostBadRequest = 22,
    CreatePostUnauthorized = 23,
    CreatePostForbidden = 24,
    CreatePostNotFound = 25,
    CreatePostTooManyRequests = 26,
    CreatePostGenericFailure = 27,
    CreatePostNoIDFound = 28,
    CreatePostThrottled = 29,
}
for name, value in pairs(uploadStatuses) do
    Enum.PhotoSharingUploadStatus[name] = value
end
local meta = Enum.PhotoSharingUploadStatusMeta
meta.MinValue, meta.MaxValue, meta.NumValues = 0, 29, 30
