"""Generated bingx announcements HTTP methods."""

from typing import Any

from .._market_http import MarketHTTP


class GeneratedAnnouncementsHTTP(MarketHTTP):
    """Announcements API methods."""

    async def get_content_v1_announcement(
        self,
        *,
        content_type: str,
        language: str | None = None,
        page: int | None = None,
        page_size: int | None = None,
    ) -> Any:  # noqa: ANN401
        """1. Get Announcements.

        Use native BingX symbols. Decimal fields are strings to preserve precision.
        Source: https://github.com/BingX-API/api-ai-skills/blob/5fb44d121b7e10ef3493bb4de21fedf7e5c98ac6/skills/announcement/api-reference.md#L7
        """
        return await self._native_public(
            "get_content_v1_announcement",
            self._native_params(
                **{
                    "contentType": content_type,
                    "language": language,
                    "page": page,
                    "pageSize": page_size,
                }
            ),
        )

    async def get_activity_v1_get_public_activity_list(
        self,
        *,
        activity_name: str | None = None,
        status: int | None = None,
        tag_url_key: str | None = None,
        page_index: int | None = None,
        page_size: int | None = None,
    ) -> Any:  # noqa: ANN401
        """Query Public Activity List.

        Use native BingX symbols. Decimal fields are strings to preserve precision.
        Source: https://bingx-api.github.io/docs-v3/#/en/Activity/Query%20Public%20Activity%20List
        """
        return await self._native_public(
            "get_activity_v1_get_public_activity_list",
            self._native_params(
                **{
                    "activityName": activity_name,
                    "status": status,
                    "tagUrlKey": tag_url_key,
                    "pageIndex": page_index,
                    "pageSize": page_size,
                }
            ),
        )

    async def get_activity_v1_get_activity_list(
        self,
        *,
        activity_name: str | None = None,
        status: int | None = None,
        tag_url_key: str | None = None,
        page_index: int | None = None,
        page_size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """Query Activity List.

        Use native BingX symbols. Decimal fields are strings to preserve precision.
        Source: https://bingx-api.github.io/docs-v3/#/en/Activity/Query%20Activity%20List
        """
        return await self._native_private(
            "get_activity_v1_get_activity_list",
            self._native_params(
                **{
                    "activityName": activity_name,
                    "status": status,
                    "tagUrlKey": tag_url_key,
                    "pageIndex": page_index,
                    "pageSize": page_size,
                    "recvWindow": recv_window,
                }
            ),
        )
