import { Link } from '@tanstack/react-router'
import { useEffect } from 'react'

export function NotFound() {
  useEffect(() => {
    document.title = 'Page not found · RWall'
  }, [])
  return (
    <div className="wrap page not-found">
      <span className="brand-mark big" aria-hidden="true" />
      <h1>Nothing here</h1>
      <p className="lede">This page doesn't exist, or it moved.</p>
      <div className="actions">
        <Link to="/" className="btn primary">
          Back to RWall
        </Link>
        <Link to="/releases" className="btn">
          Releases
        </Link>
      </div>
    </div>
  )
}
